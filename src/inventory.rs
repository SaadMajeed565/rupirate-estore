//! Multi-source inventory: warehouses, per-source stock, reservations and
//! the stock-movement ledger.
//!
//! Source of truth: `inventory_items` (on-hand `quantity` and `reserved`
//! per source). The `products.stock` / `product_variants.stock` columns
//! mirror total *available* (quantity − reserved across sources) so every
//! existing storefront/admin read keeps its meaning; they are recomputed
//! after each inventory mutation and never written directly elsewhere.
//!
//! Checkout reserves units from active sources in priority order (sources
//! assigned to the order's channel, plus unassigned sources, are eligible;
//! the reservation splits across sources when one cannot cover the line).
//! Payment deducts the reservation (on-hand drops); cancellation, payment
//! failure and expiry release it. Backorder policies `allow`/`notify`
//! reserve past zero on the default source, so available stock goes
//! negative until restocked — that negative is the owed quantity.
//!
//! No rupirate package owns warehouse stock (checked the facade feature
//! list); alerts use the framework's notifications, expiry the framework
//! scheduler. This module is store domain logic only.

use laravel::model::create;
use laravel::prelude::*;
use laravel::time::{Dates, Timestamp};

use crate::models::{
    InventoryItem, InventoryReservation, InventorySource, InventorySourceChannel, LowStockAlertState, Order, Product,
    ProductVariant, StockMovement, StoreSetting,
};
use crate::notifications;

/// Default unpaid-reservation TTL. Admins can override both values in
/// Settings; offline methods (bank transfer / cash on delivery) get the
/// longer window because payment confirmation is manual.
pub const RESERVATION_TTL_HOURS: i64 = 48;
pub const OFFLINE_RESERVATION_TTL_HOURS: i64 = 168;

pub async fn reservation_ttl_hours(offline: bool) -> i64 {
    if offline {
        StoreSetting::get_i64("offline_reservation_ttl_hours", OFFLINE_RESERVATION_TTL_HOURS)
            .await
            .clamp(1, 24 * 365)
    } else {
        StoreSetting::get_i64("reservation_ttl_hours", RESERVATION_TTL_HOURS)
            .await
            .clamp(1, 24 * 365)
    }
}

/// One stock pool a cart/order line draws from.
#[derive(Clone, Copy, Debug)]
pub struct Pool {
    pub product_id: i64,
    pub variant_id: Option<i64>,
}

impl Pool {
    pub fn product(product_id: i64) -> Self {
        Self {
            product_id,
            variant_id: None,
        }
    }

    pub fn variant(product_id: i64, variant_id: i64) -> Self {
        Self {
            product_id,
            variant_id: Some(variant_id),
        }
    }
}

pub async fn ensure_default_source() -> laravel::Result<InventorySource> {
    if let Some(source) = InventorySource::query()
        .filter(InventorySource::is_default.eq(true))
        .order_by(InventorySource::id.asc())
        .first()
        .await?
    {
        return Ok(source);
    }
    if let Some(source) = InventorySource::query()
        .order_by(InventorySource::priority.asc())
        .order_by(InventorySource::id.asc())
        .first()
        .await?
    {
        return Ok(source);
    }
    create!(InventorySource {
        name: "Default warehouse".to_string(),
        code: "default".to_string(),
        address: None::<String>,
        country: None::<String>,
        priority: 0_i64,
        is_default: true,
        is_active: true,
    })
    .await
}

pub async fn active_sources() -> Vec<InventorySource> {
    InventorySource::query()
        .filter(InventorySource::is_active.eq(true))
        .order_by(InventorySource::priority.asc())
        .order_by(InventorySource::id.asc())
        .get()
        .await
        .unwrap_or_default()
}

fn pool_query(pool: Pool) -> laravel::db::Builder<InventoryItem> {
    let query = InventoryItem::query().filter(InventoryItem::product_id.eq(pool.product_id));
    match pool.variant_id {
        Some(variant_id) => query.filter(InventoryItem::variant_id.eq(variant_id)),
        None => query.filter(InventoryItem::variant_id.is_null()),
    }
}

pub async fn items_for(pool: Pool) -> laravel::Result<Vec<InventoryItem>> {
    pool_query(pool)
        .order_by(InventoryItem::inventory_source_id.asc())
        .get()
        .await
}

/// Materialize inventory rows for a pool that predates this phase (or was
/// created by a factory/seeder): its current `stock` becomes on-hand in
/// the default source. No-op once any row exists.
pub async fn ensure_pool(pool: Pool) -> laravel::Result<Vec<InventoryItem>> {
    let items = items_for(pool).await?;
    if !items.is_empty() {
        return Ok(items);
    }
    let stock = match pool.variant_id {
        Some(variant_id) => ProductVariant::find(variant_id)
            .await?
            .map(|variant| variant.stock)
            .unwrap_or(0),
        None => Product::find(pool.product_id)
            .await?
            .map(|product| product.stock)
            .unwrap_or(0),
    };
    let source = ensure_default_source().await?;
    let item = create!(InventoryItem {
        inventory_source_id: source.id,
        product_id: pool.product_id,
        variant_id: pool.variant_id,
        quantity: stock,
        reserved: 0_i64,
    })
    .await?;
    Ok(vec![item])
}

pub async fn item_for(source_id: i64, pool: Pool) -> laravel::Result<InventoryItem> {
    ensure_pool(pool).await?;
    if let Some(item) = pool_query(pool)
        .filter(InventoryItem::inventory_source_id.eq(source_id))
        .first()
        .await?
    {
        return Ok(item);
    }
    create!(InventoryItem {
        inventory_source_id: source_id,
        product_id: pool.product_id,
        variant_id: pool.variant_id,
        quantity: 0_i64,
        reserved: 0_i64,
    })
    .await
}

pub async fn available(pool: Pool) -> laravel::Result<i64> {
    Ok(ensure_pool(pool).await?.iter().map(|item| item.available()).sum())
}

/// Recompute the mirrored available total on the product/variant row.
pub async fn sync_pool(pool: Pool) -> laravel::Result<i64> {
    let total = available(pool).await?;
    match pool.variant_id {
        Some(variant_id) => {
            ProductVariant::query()
                .filter(ProductVariant::id.eq(variant_id))
                .update()
                .stock(total)
                .await?;
        }
        None => {
            Product::query()
                .filter(Product::id.eq(pool.product_id))
                .update()
                .stock(total)
                .await?;
        }
    }
    check_low_stock(pool).await;
    Ok(total)
}

async fn record_movement(
    item: &InventoryItem,
    kind: &str,
    quantity: i64,
    order_id: Option<i64>,
    reason: Option<String>,
) -> laravel::Result<()> {
    let _ = create!(StockMovement {
        inventory_item_id: Some(item.id),
        inventory_source_id: Some(item.inventory_source_id),
        product_id: Some(item.product_id),
        variant_id: item.variant_id,
        order_id,
        kind: kind.to_string(),
        quantity,
        reason,
    })
    .await?;
    Ok(())
}

/// Once-per-crossing low-stock alert. Called from `sync_pool`, so every
/// availability mutation is covered: crossing to/below the threshold
/// alerts once (admin notification + queued mail) and records the state;
/// recovering above the threshold resets it, so the next crossing alerts
/// again. Staying below the threshold never re-alerts.
pub async fn check_low_stock(pool: Pool) {
    let Ok(Some(product)) = Product::find(pool.product_id).await else {
        return;
    };
    if !product.is_active || matches!(product.product_type.as_str(), "virtual" | "downloadable" | "grouped") {
        return;
    }
    let Ok(total) = available(pool).await else {
        return;
    };
    let variant_key = pool.variant_id.unwrap_or(0);
    let state = LowStockAlertState::query()
        .filter(LowStockAlertState::product_id.eq(pool.product_id) & LowStockAlertState::variant_id.eq(variant_key))
        .first()
        .await
        .ok()
        .flatten();
    if total > product.low_stock_threshold {
        if let Some(state) = state.filter(|state| state.alerted) {
            let _ = LowStockAlertState::query()
                .filter(LowStockAlertState::id.eq(state.id))
                .update()
                .alerted(false)
                .await;
        }
        return;
    }
    if state.as_ref().map(|state| state.alerted).unwrap_or(false) {
        return;
    }
    // Claim the crossing before notifying so concurrent mutations cannot
    // double-alert; a lost claim means another mutation already alerted.
    let claimed = match &state {
        Some(state) => LowStockAlertState::query()
            .filter(LowStockAlertState::id.eq(state.id) & LowStockAlertState::alerted.eq(false))
            .update()
            .alerted(true)
            .await
            .map(|affected| affected == 1)
            .unwrap_or(false),
        None => create!(LowStockAlertState {
            product_id: pool.product_id,
            variant_id: variant_key,
            alerted: true,
        })
        .await
        .is_ok(),
    };
    if !claimed {
        return;
    }
    let (name, sku) = match pool.variant_id {
        Some(variant_id) => match ProductVariant::find(variant_id).await {
            Ok(Some(variant)) => (
                format!("{} \u{2014} {}", product.name, variant.name),
                variant.sku.or_else(|| product.sku.clone()),
            ),
            _ => (product.name.clone(), product.sku.clone()),
        },
        None => (product.name.clone(), product.sku.clone()),
    };
    crate::operations::notify_admins(
        "low_stock",
        &format!("Low stock: {name}"),
        &format!("{total} available (threshold {}).", product.low_stock_threshold),
        Some("/admin/inventory"),
        // Crossing-scoped: the timestamp keeps each crossing's admin
        // notification distinct while the state row gates repeats.
        Some(&format!(
            "low_stock:{}:{}:{}",
            pool.product_id,
            variant_key,
            laravel::now().timestamp()
        )),
        Some("inventory.manage"),
    )
    .await;
    notifications::notify_admins_low_stock(name, sku, total, product.low_stock_threshold).await;
}

/// Sources eligible to fulfil an order on `channel_id`, in priority order:
/// unassigned sources plus sources assigned to that channel. When every
/// source is assigned elsewhere, all active sources are eligible so a
/// misconfiguration cannot strand checkout.
async fn eligible_sources(channel_id: Option<i64>) -> Vec<InventorySource> {
    let sources = active_sources().await;
    let Some(channel_id) = channel_id else {
        return sources;
    };
    let assignments = InventorySourceChannel::query().get().await.unwrap_or_default();
    if assignments.is_empty() {
        return sources;
    }
    let eligible: Vec<InventorySource> = sources
        .iter()
        .filter(|source| {
            let assigned: Vec<i64> = assignments
                .iter()
                .filter(|row| row.inventory_source_id == source.id)
                .map(|row| row.channel_id)
                .collect();
            assigned.is_empty() || assigned.contains(&channel_id)
        })
        .cloned()
        .collect();
    if eligible.is_empty() { sources } else { eligible }
}

/// Reserve `quantity` units of a pool for an order, splitting across
/// eligible sources by priority. Returns false (reserving nothing) when
/// stock is short and backorders are not allowed.
pub async fn reserve(
    order_id: i64,
    order_item_id: Option<i64>,
    pool: Pool,
    quantity: i64,
    channel_id: Option<i64>,
    allow_backorder: bool,
) -> laravel::Result<bool> {
    reserve_with_ttl(
        order_id,
        order_item_id,
        pool,
        quantity,
        channel_id,
        allow_backorder,
        reservation_ttl_hours(false).await,
    )
    .await
}

pub async fn reserve_with_ttl(
    order_id: i64,
    order_item_id: Option<i64>,
    pool: Pool,
    quantity: i64,
    channel_id: Option<i64>,
    allow_backorder: bool,
    ttl_hours: i64,
) -> laravel::Result<bool> {
    if quantity <= 0 {
        return Ok(true);
    }
    ensure_pool(pool).await?;
    let sources = eligible_sources(channel_id).await;
    let mut remaining = quantity;
    let mut made: Vec<InventoryReservation> = Vec::new();

    for source in &sources {
        if remaining == 0 {
            break;
        }
        let item = item_for(source.id, pool).await?;
        let take = item.available().max(0).min(remaining);
        if take == 0 {
            continue;
        }
        // Optimistic guard on the reserved count we just read.
        let affected = InventoryItem::query()
            .filter(InventoryItem::id.eq(item.id) & InventoryItem::reserved.eq(item.reserved))
            .update()
            .reserved(item.reserved + take)
            .await?;
        if affected != 1 {
            continue;
        }
        let reservation = create!(InventoryReservation {
            order_id,
            order_item_id,
            inventory_item_id: item.id,
            product_id: pool.product_id,
            variant_id: pool.variant_id,
            quantity: take,
            status: "reserved".to_string(),
            expires_at: Some(laravel::now().plus(ttl_hours.clamp(1, 24 * 365).hours()).timestamp()),
        })
        .await?;
        record_movement(&item, "reserve", take, Some(order_id), None).await?;
        made.push(reservation);
        remaining -= take;
    }

    if remaining > 0 {
        if !allow_backorder {
            for reservation in made {
                release_reservation(&reservation, "released").await?;
            }
            sync_pool(pool).await?;
            return Ok(false);
        }
        // Backorder remainder sits on the default source; available goes
        // negative until restocked.
        let source = ensure_default_source().await?;
        let item = item_for(source.id, pool).await?;
        InventoryItem::query()
            .filter(InventoryItem::id.eq(item.id))
            .increment(InventoryItem::reserved, remaining)
            .await?;
        let _ = create!(InventoryReservation {
            order_id,
            order_item_id,
            inventory_item_id: item.id,
            product_id: pool.product_id,
            variant_id: pool.variant_id,
            quantity: remaining,
            status: "reserved".to_string(),
            expires_at: Some(laravel::now().plus(ttl_hours.clamp(1, 24 * 365).hours()).timestamp()),
        })
        .await?;
        record_movement(
            &item,
            "reserve",
            remaining,
            Some(order_id),
            Some("backorder".to_string()),
        )
        .await?;
    }

    sync_pool(pool).await?;
    check_low_stock(pool).await;
    Ok(true)
}

async fn release_reservation(reservation: &InventoryReservation, status: &str) -> laravel::Result<()> {
    let affected = InventoryReservation::query()
        .filter(InventoryReservation::id.eq(reservation.id) & InventoryReservation::status.eq("reserved".to_string()))
        .update()
        .status(status.to_string())
        .await?;
    if affected != 1 {
        return Ok(());
    }
    if let Some(item) = InventoryItem::find(reservation.inventory_item_id).await? {
        InventoryItem::query()
            .filter(InventoryItem::id.eq(item.id))
            .decrement(InventoryItem::reserved, reservation.quantity)
            .await?;
        record_movement(&item, "release", reservation.quantity, Some(reservation.order_id), None).await?;
    }
    Ok(())
}

/// Release every still-reserved unit of an order. Returns how many
/// reservation rows were released (0 for pre-inventory orders).
pub async fn release_order(order_id: i64, status: &str) -> laravel::Result<usize> {
    let reservations = InventoryReservation::query()
        .filter(InventoryReservation::order_id.eq(order_id) & InventoryReservation::status.eq("reserved".to_string()))
        .get()
        .await?;
    let mut pools: Vec<Pool> = Vec::new();
    for reservation in &reservations {
        release_reservation(reservation, status).await?;
        let pool = Pool {
            product_id: reservation.product_id,
            variant_id: reservation.variant_id,
        };
        if !pools
            .iter()
            .any(|p| p.product_id == pool.product_id && p.variant_id == pool.variant_id)
        {
            pools.push(pool);
        }
    }
    for pool in pools {
        sync_pool(pool).await?;
    }
    Ok(reservations.len())
}

/// Deduct an order's reservations from on-hand stock (payment captured /
/// shipment). Idempotent: only `reserved` rows move.
pub async fn deduct_order(order_id: i64) -> laravel::Result<usize> {
    let reservations = InventoryReservation::query()
        .filter(InventoryReservation::order_id.eq(order_id) & InventoryReservation::status.eq("reserved".to_string()))
        .get()
        .await?;
    let mut deducted = 0;
    for reservation in &reservations {
        let affected = InventoryReservation::query()
            .filter(
                InventoryReservation::id.eq(reservation.id) & InventoryReservation::status.eq("reserved".to_string()),
            )
            .update()
            .status("deducted".to_string())
            .await?;
        if affected != 1 {
            continue;
        }
        if let Some(item) = InventoryItem::find(reservation.inventory_item_id).await? {
            InventoryItem::query()
                .filter(InventoryItem::id.eq(item.id))
                .update()
                .quantity(item.quantity - reservation.quantity)
                .reserved(item.reserved - reservation.quantity)
                .await?;
            record_movement(&item, "deduct", reservation.quantity, Some(order_id), None).await?;
        }
        deducted += 1;
    }
    Ok(deducted)
}

/// Deduct the shipped portion of one order line from its reservations.
///
/// Stock reconciliation: payment deducts every reservation
/// (`deduct_order`); shipment deducts only the shipped fraction, so a
/// cash-on-delivery order shipped before payment leaves the remainder
/// reserved for the later payment deduction, and a shipment created
/// after payment finds nothing reserved and deducts nothing. Either
/// way each unit leaves on-hand exactly once. Bundle lines reserve
/// component pools at multiples of the line quantity, so the target is
/// computed per reservation group as a fraction of its original total.
pub async fn deduct_order_item_shipment(
    order_id: i64,
    order_item_id: i64,
    shipped_before: i64,
    shipped_after: i64,
    ordered_quantity: i64,
) -> laravel::Result<usize> {
    if ordered_quantity <= 0 || shipped_after <= shipped_before {
        return Ok(0);
    }
    let reservations = InventoryReservation::query()
        .filter(
            InventoryReservation::order_id.eq(order_id) & InventoryReservation::order_item_id.eq(Some(order_item_id)),
        )
        .order_by(InventoryReservation::id.asc())
        .get()
        .await?;
    // Group by inventory item so split reservations reconcile together.
    let mut groups: Vec<(i64, i64, i64)> = Vec::new(); // item_id, original, deducted
    for reservation in &reservations {
        if reservation.status == "released" || reservation.status == "expired" {
            continue;
        }
        match groups.iter_mut().find(|group| group.0 == reservation.inventory_item_id) {
            Some(group) => {
                group.1 += reservation.quantity;
                if reservation.status == "deducted" {
                    group.2 += reservation.quantity;
                }
            }
            None => groups.push((
                reservation.inventory_item_id,
                reservation.quantity,
                if reservation.status == "deducted" {
                    reservation.quantity
                } else {
                    0
                },
            )),
        }
    }
    let mut deducted_units = 0;
    for (item_id, original, already) in groups {
        let target = (original * shipped_after.min(ordered_quantity)) / ordered_quantity;
        let mut remaining = target - already;
        if remaining <= 0 {
            continue;
        }
        for reservation in reservations
            .iter()
            .filter(|row| row.inventory_item_id == item_id && row.status == "reserved")
        {
            if remaining == 0 {
                break;
            }
            let take = reservation.quantity.min(remaining);
            if take == reservation.quantity {
                InventoryReservation::query()
                    .filter(
                        InventoryReservation::id.eq(reservation.id)
                            & InventoryReservation::status.eq("reserved".to_string()),
                    )
                    .update()
                    .status("deducted".to_string())
                    .await?;
            } else {
                // Split: the shipped part becomes its own deducted row.
                InventoryReservation::query()
                    .filter(InventoryReservation::id.eq(reservation.id))
                    .update()
                    .quantity(reservation.quantity - take)
                    .await?;
                let _ = create!(InventoryReservation {
                    order_id,
                    order_item_id: Some(order_item_id),
                    inventory_item_id: item_id,
                    product_id: reservation.product_id,
                    variant_id: reservation.variant_id,
                    quantity: take,
                    status: "deducted".to_string(),
                    expires_at: None::<Timestamp>,
                })
                .await?;
            }
            if let Some(item) = InventoryItem::find(item_id).await? {
                InventoryItem::query()
                    .filter(InventoryItem::id.eq(item.id))
                    .update()
                    .quantity(item.quantity - take)
                    .reserved(item.reserved - take)
                    .await?;
                record_movement(&item, "deduct", take, Some(order_id), Some("shipment".to_string())).await?;
                sync_pool(Pool {
                    product_id: item.product_id,
                    variant_id: item.variant_id,
                })
                .await?;
            }
            remaining -= take;
            deducted_units += take;
        }
    }
    Ok(deducted_units as usize)
}

/// Put returned/refunded units back on hand in one source.
pub async fn restock(
    source_id: i64,
    pool: Pool,
    quantity: i64,
    order_id: Option<i64>,
    reason: &str,
) -> laravel::Result<()> {
    if quantity <= 0 {
        return Ok(());
    }
    let item = item_for(source_id, pool).await?;
    InventoryItem::query()
        .filter(InventoryItem::id.eq(item.id))
        .increment(InventoryItem::quantity, quantity)
        .await?;
    record_movement(&item, "restock", quantity, order_id, Some(reason.to_string())).await?;
    sync_pool(pool).await?;
    Ok(())
}

/// Release reservations whose TTL passed while the order is still unpaid,
/// cancelling those orders. Run hourly by the scheduler; returns the
/// number of orders expired.
pub async fn expire_reservations() -> laravel::Result<usize> {
    let now: Timestamp = laravel::now().timestamp();
    let stale = InventoryReservation::query()
        .filter(
            InventoryReservation::status.eq("reserved".to_string())
                & InventoryReservation::expires_at.is_not_null()
                & InventoryReservation::expires_at.le(now),
        )
        .get()
        .await?;
    let mut order_ids: Vec<i64> = Vec::new();
    for reservation in stale {
        if !order_ids.contains(&reservation.order_id) {
            order_ids.push(reservation.order_id);
        }
    }
    let mut expired = 0;
    for order_id in order_ids {
        let Some(order) = Order::find(order_id).await? else {
            continue;
        };
        if order.payment_status == "paid" || order.stock_released {
            continue;
        }
        if crate::orders::release_order_reservation_as(order_id, "cancelled", "failed", "expired").await? {
            expired += 1;
        }
    }
    Ok(expired)
}

/// Set a pool's total available stock (admin product/variant form): the
/// delta lands on the default source as an adjustment.
pub async fn set_available(pool: Pool, target: i64, reason: &str) -> laravel::Result<i64> {
    ensure_pool(pool).await?;
    let current = available(pool).await?;
    let delta = target - current;
    if delta != 0 {
        let source = ensure_default_source().await?;
        adjust(source.id, pool, delta, Some(reason.to_string())).await?;
    }
    sync_pool(pool).await
}

/// Adjust on-hand quantity in one source by a signed delta, with reason.
pub async fn adjust(source_id: i64, pool: Pool, delta: i64, reason: Option<String>) -> laravel::Result<InventoryItem> {
    let item = item_for(source_id, pool).await?;
    if delta != 0 {
        InventoryItem::query()
            .filter(InventoryItem::id.eq(item.id))
            .update()
            .quantity(item.quantity + delta)
            .await?;
        record_movement(&item, "adjust", delta, None, reason).await?;
    }
    sync_pool(pool).await?;
    if delta < 0 {
        check_low_stock(pool).await;
    }
    InventoryItem::find(item.id)
        .await?
        .ok_or_else(|| laravel::abort_with(500, "inventory item vanished"))
}

/// Set on-hand quantity in one source to an exact value (admin grid).
pub async fn set_quantity(
    source_id: i64,
    pool: Pool,
    quantity: i64,
    reason: Option<String>,
) -> laravel::Result<InventoryItem> {
    let item = item_for(source_id, pool).await?;
    adjust(source_id, pool, quantity - item.quantity, reason).await
}

/// Move available units between sources. Fails when the origin does not
/// have enough available (reserved units cannot move).
pub async fn transfer(pool: Pool, from_source_id: i64, to_source_id: i64, quantity: i64) -> laravel::Result<bool> {
    if quantity <= 0 || from_source_id == to_source_id {
        return Ok(false);
    }
    let from = item_for(from_source_id, pool).await?;
    if from.available() < quantity {
        return Ok(false);
    }
    let to = item_for(to_source_id, pool).await?;
    let affected = InventoryItem::query()
        .filter(InventoryItem::id.eq(from.id) & InventoryItem::quantity.eq(from.quantity))
        .update()
        .quantity(from.quantity - quantity)
        .await?;
    if affected != 1 {
        return Ok(false);
    }
    InventoryItem::query()
        .filter(InventoryItem::id.eq(to.id))
        .increment(InventoryItem::quantity, quantity)
        .await?;
    record_movement(&from, "transfer_out", quantity, None, None).await?;
    record_movement(&to, "transfer_in", quantity, None, None).await?;
    sync_pool(pool).await?;
    Ok(true)
}

/// Pools at or below their product's low-stock threshold (admin list).
pub async fn low_stock_pools() -> Vec<(Product, Option<ProductVariant>, i64)> {
    let products = Product::query()
        .filter(Product::is_active.eq(true))
        .order_by(Product::stock.asc())
        .get()
        .await
        .unwrap_or_default();
    let mut rows = Vec::new();
    for product in products {
        if matches!(product.product_type.as_str(), "virtual" | "downloadable" | "grouped") {
            continue;
        }
        if product.is_configurable() {
            let variants = ProductVariant::query()
                .filter(ProductVariant::product_id.eq(product.id) & ProductVariant::is_active.eq(true))
                .order_by(ProductVariant::stock.asc())
                .get()
                .await
                .unwrap_or_default();
            for variant in variants {
                if variant.stock <= product.low_stock_threshold {
                    rows.push((product.clone(), Some(variant.clone()), variant.stock));
                }
            }
        } else if product.stock <= product.low_stock_threshold {
            rows.push((product.clone(), None, product.stock));
        }
    }
    rows
}
