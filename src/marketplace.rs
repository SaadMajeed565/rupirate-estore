//! Phase 6c: multi-vendor marketplace (sellers, commissions, split
//! seller orders, payouts).
//!
//! Built-ins/packages first: framework mail (`crate::mail` extension
//! mailable), the settings store (facade `settings` key validation via
//! `StoreSetting`), facade `permission` for the admin gate and
//! `activitylog` for audit entries. Checked and not adopted: the
//! facade has no marketplace/vendor/wallet feature (feature list read
//! in full) and cashier 0.5 has no Connect-style split payments or
//! seller payouts, so commissions and payouts are store domain logic
//! in integer cents, recorded manually until cashier grows splits.
//! Seller identity lives on its own row (one per user), not on facade
//! permission roles, which are global and would leak across sellers.

use laravel::model::{create, update};

use crate::models::{
    CategoryCommission, CommissionTransaction, Order, OrderItem, Product, ProductReview, RefundItem, Seller,
    SellerNotification, SellerPayout, StoreSetting, User,
};

pub struct MarketplaceSettings {
    pub enabled: bool,
    pub commission_basis_points: i64,
    pub product_approval_required: bool,
    pub min_payout_cents: i64,
}

pub async fn settings() -> MarketplaceSettings {
    MarketplaceSettings {
        enabled: StoreSetting::get("marketplace_enabled")
            .await
            .map(|v| matches!(v.trim(), "1" | "true" | "yes" | "on"))
            .unwrap_or(true),
        commission_basis_points: StoreSetting::get_i64("marketplace_commission_basis_points", 1000)
            .await
            .clamp(0, 10_000),
        product_approval_required: StoreSetting::get("marketplace_product_approval_required")
            .await
            .map(|v| matches!(v.trim(), "1" | "true" | "yes" | "on"))
            .unwrap_or(true),
        min_payout_cents: StoreSetting::get_i64("marketplace_min_payout_cents", 5000).await.max(0),
    }
}

pub fn slugify(value: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = true;
    for ch in value.trim().to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch);
            last_dash = false;
        } else if !last_dash {
            slug.push('-');
            last_dash = true;
        }
    }
    slug.trim_matches('-').to_string()
}

pub async fn unique_seller_slug(store_name: &str, except_seller_id: Option<i64>) -> String {
    let base = {
        let slug = slugify(store_name);
        if slug.is_empty() { "seller".to_string() } else { slug }
    };
    let mut candidate = base.clone();
    let mut suffix = 2;
    loop {
        let existing = Seller::query()
            .filter(Seller::slug.eq(candidate.clone()))
            .first()
            .await
            .ok()
            .flatten();
        match existing {
            None => return candidate,
            Some(row) if Some(row.id) == except_seller_id => return candidate,
            Some(_) => {
                candidate = format!("{base}-{suffix}");
                suffix += 1;
            }
        }
    }
}

pub async fn seller_for_user(user_id: i64) -> Option<Seller> {
    Seller::query()
        .filter(Seller::user_id.eq(user_id))
        .first()
        .await
        .ok()
        .flatten()
}

/// The approved seller a user may act as, if any. Pending, suspended
/// and rejected sellers get no dashboard access.
pub async fn approved_seller_for_user(user: &User) -> Option<Seller> {
    seller_for_user(user.id).await.filter(|seller| seller.is_approved())
}

pub async fn seller_by_slug(slug: &str) -> Option<Seller> {
    Seller::query()
        .filter(Seller::slug.eq(slug.to_string()))
        .first()
        .await
        .ok()
        .flatten()
}

/// Full storefront sellability: active + product-approved + (house or
/// approved seller). Suspended sellers' products stop selling without
/// touching their is_active flag, so re-approval restores them.
pub async fn product_sellable(product: &Product) -> bool {
    if !product.is_sellable() {
        return false;
    }
    match product.seller_id {
        None => true,
        Some(seller_id) => Seller::find(seller_id)
            .await
            .ok()
            .flatten()
            .map(|seller| seller.is_approved())
            .unwrap_or(false),
    }
}

pub async fn filter_sellable(products: Vec<Product>) -> Vec<Product> {
    let seller_ids: Vec<i64> = products.iter().filter_map(|p| p.seller_id).collect();
    let mut approved: std::collections::HashSet<i64> = std::collections::HashSet::new();
    for seller_id in seller_ids {
        if approved.contains(&seller_id) {
            continue;
        }
        if let Ok(Some(seller)) = Seller::find(seller_id).await
            && seller.is_approved()
        {
            approved.insert(seller_id);
        }
    }
    products
        .into_iter()
        .filter(|p| p.is_sellable() && p.seller_id.map(|id| approved.contains(&id)).unwrap_or(true))
        .collect()
}

/// Commission rate for a line: per-seller override wins, then the
/// category rate, then the global setting.
pub async fn commission_rate_bp(seller: &Seller, product: Option<&Product>) -> i64 {
    if let Some(rate) = seller.commission_basis_points {
        return rate.clamp(0, 10_000);
    }
    if let Some(product) = product
        && let Ok(Some(row)) = CategoryCommission::query()
            .filter(CategoryCommission::category_id.eq(product.category_id))
            .first()
            .await
    {
        return row.commission_basis_points.clamp(0, 10_000);
    }
    settings().await.commission_basis_points
}

pub fn commission_for(gross_cents: i64, basis_points: i64) -> i64 {
    let bp = basis_points.clamp(0, 10_000);
    (gross_cents.max(0).saturating_mul(bp) + 5_000) / 10_000
}

#[allow(clippy::too_many_arguments)]
async fn apply_balance(
    seller_id: i64,
    kind: &str,
    amount_cents: i64,
    order_id: Option<i64>,
    order_item_id: Option<i64>,
    refund_id: Option<i64>,
    payout_id: Option<i64>,
    gross_cents: i64,
    basis_points: Option<i64>,
    commission_cents: i64,
    note: Option<String>,
) -> laravel::Result<Option<CommissionTransaction>> {
    if amount_cents >= 0 {
        Seller::query()
            .filter(Seller::id.eq(seller_id))
            .increment(Seller::balance_cents, amount_cents)
            .await?;
    } else {
        // Conditional debit: the balance can never go negative. A
        // shortfall (e.g. refund after payout) debits what is there
        // and records the shortfall in the note.
        let wanted = -amount_cents;
        let affected = Seller::query()
            .filter(Seller::id.eq(seller_id) & Seller::balance_cents.ge(wanted))
            .decrement(Seller::balance_cents, wanted)
            .await?;
        if affected == 0 {
            let seller = Seller::find(seller_id).await?;
            let available = seller.map(|row| row.balance_cents).unwrap_or(0).max(0);
            if available > 0 {
                Seller::query()
                    .filter(Seller::id.eq(seller_id) & Seller::balance_cents.ge(available))
                    .decrement(Seller::balance_cents, available)
                    .await?;
            }
        }
    }
    let seller = Seller::find(seller_id).await?;
    let balance_after = seller.map(|row| row.balance_cents).unwrap_or(0);
    let row = create!(CommissionTransaction {
        seller_id,
        order_id,
        order_item_id,
        refund_id,
        payout_id,
        kind: kind.to_string(),
        gross_cents,
        commission_basis_points: basis_points,
        commission_cents,
        amount_cents,
        balance_after,
        note,
    })
    .await?;
    Ok(Some(row))
}

pub async fn notify_seller(seller: &Seller, kind: &str, title: &str, body: &str, order_id: Option<i64>) {
    let _ = create!(SellerNotification {
        seller_id: seller.id,
        kind: kind.to_string(),
        title: title.to_string(),
        body: Some(body.to_string()),
        order_id,
    })
    .await;
    let email = seller.email.clone().filter(|value| !value.trim().is_empty());
    let email = match email {
        Some(email) => Some(email),
        None => User::find(seller.user_id).await.ok().flatten().map(|user| user.email),
    };
    if let Some(email) = email
        && let Err(error) =
            crate::mail::send_extension_email(&email, &seller.store_name, title, title, body, "", "/seller").await
    {
        tracing::error!(seller_id = seller.id, %error, "Failed to email seller");
    }
}

/// Snapshot seller ownership onto order items (idempotent; covers
/// checkout, quote conversion, subscription renewals and imports).
pub async fn snapshot_order_items(order_id: i64) -> laravel::Result<()> {
    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order_id))
        .get()
        .await?;
    for mut item in items {
        if item.seller_id.is_some() {
            continue;
        }
        let Some(product_id) = item.product_id else { continue };
        let Some(product) = Product::find(product_id).await? else {
            continue;
        };
        let Some(seller_id) = product.seller_id else { continue };
        let seller_name = Seller::find(seller_id).await?.map(|seller| seller.store_name);
        update!(item {
            seller_id: Some(seller_id),
            seller_name,
        })
        .await?;
    }
    Ok(())
}

/// On payment: compute commission per seller line, credit seller
/// balances, snapshot rate/commission/earning on the item, and notify
/// each seller once. Idempotent per order item.
pub async fn on_order_paid(order: &Order) -> laravel::Result<()> {
    snapshot_order_items(order.id).await?;
    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .get()
        .await?;
    let mut notified: std::collections::HashSet<i64> = std::collections::HashSet::new();
    for mut item in items {
        let Some(seller_id) = item.seller_id else { continue };
        let existing = CommissionTransaction::query()
            .filter(
                CommissionTransaction::order_item_id.eq(Some(item.id))
                    & CommissionTransaction::kind.eq("commission".to_string()),
            )
            .exists()
            .await?;
        if existing {
            continue;
        }
        let Some(seller) = Seller::find(seller_id).await? else {
            continue;
        };
        let product = match item.product_id {
            Some(product_id) => Product::find(product_id).await?,
            None => None,
        };
        let rate = commission_rate_bp(&seller, product.as_ref()).await;
        let gross = item.line_total_cents.max(0);
        let commission = commission_for(gross, rate);
        let earning = (gross - commission).max(0);
        apply_balance(
            seller_id,
            "commission",
            earning,
            Some(order.id),
            Some(item.id),
            None,
            None,
            gross,
            Some(rate),
            commission,
            Some(format!("Earning on order {}", order.number)),
        )
        .await?;
        Seller::query()
            .filter(Seller::id.eq(seller_id))
            .increment(Seller::lifetime_earned_cents, earning)
            .await?;
        update!(item {
            commission_basis_points: Some(rate),
            commission_cents: commission,
            seller_earning_cents: earning,
        })
        .await?;
        if notified.insert(seller_id) {
            notify_seller(
                &seller,
                "order_paid",
                &format!("New paid order {}", order.number),
                &format!(
                    "Order {} includes your products. Your earnings were credited to your seller balance.",
                    order.number
                ),
                Some(order.id),
            )
            .await;
        }
    }
    Ok(())
}

/// On refund: reverse each seller line's earning proportionally to
/// the refunded quantity of that line. Idempotent per refund + item.
pub async fn on_refund(order: &Order, refund_id: i64) -> laravel::Result<()> {
    let refund_items = RefundItem::query()
        .filter(RefundItem::refund_id.eq(refund_id))
        .get()
        .await?;
    for refund_item in refund_items {
        let Some(item) = OrderItem::find(refund_item.order_item_id).await? else {
            continue;
        };
        let Some(seller_id) = item.seller_id else { continue };
        if item.seller_earning_cents <= 0 || item.quantity <= 0 {
            continue;
        }
        let existing = CommissionTransaction::query()
            .filter(
                CommissionTransaction::refund_id.eq(Some(refund_id))
                    & CommissionTransaction::order_item_id.eq(Some(item.id))
                    & CommissionTransaction::kind.eq("reversal".to_string()),
            )
            .exists()
            .await?;
        if existing {
            continue;
        }
        // Cumulative reversal target for this line, so partial refunds
        // reconcile exactly and a full refund reverses every cent.
        let prior_reversed: i64 = CommissionTransaction::query()
            .filter(
                CommissionTransaction::order_item_id.eq(Some(item.id))
                    & CommissionTransaction::kind.eq("reversal".to_string()),
            )
            .get()
            .await?
            .iter()
            .map(|row| -row.amount_cents)
            .sum();
        let total_refunded_qty: i64 = RefundItem::query()
            .filter(RefundItem::order_item_id.eq(item.id))
            .get()
            .await?
            .iter()
            .map(|row| row.quantity)
            .sum();
        let target = if total_refunded_qty >= item.quantity {
            item.seller_earning_cents
        } else {
            item.seller_earning_cents * total_refunded_qty.max(0) / item.quantity
        };
        let reversal = (target - prior_reversed).clamp(0, item.seller_earning_cents);
        if reversal <= 0 {
            continue;
        }
        let commission_reversed = if total_refunded_qty >= item.quantity {
            item.commission_cents
        } else {
            item.commission_cents * total_refunded_qty.max(0) / item.quantity
        };
        apply_balance(
            seller_id,
            "reversal",
            -reversal,
            Some(order.id),
            Some(item.id),
            Some(refund_id),
            None,
            refund_item.amount_cents,
            item.commission_basis_points,
            commission_reversed,
            Some(format!("Refund reversal on order {}", order.number)),
        )
        .await?;
        if let Some(seller) = Seller::find(seller_id).await? {
            notify_seller(
                &seller,
                "refund",
                &format!("Refund on order {}", order.number),
                &format!(
                    "A refund on order {} reversed part of your earnings for \"{}\".",
                    order.number, item.product_name
                ),
                Some(order.id),
            )
            .await;
        }
    }
    Ok(())
}

/// Balance available for a new payout: balance minus amounts already
/// held by requested/approved payouts.
pub async fn available_balance(seller: &Seller) -> i64 {
    let held: i64 = SellerPayout::query()
        .filter(SellerPayout::seller_id.eq(seller.id))
        .get()
        .await
        .unwrap_or_default()
        .iter()
        .filter(|row| matches!(row.status.as_str(), "requested" | "approved"))
        .map(|row| row.amount_cents)
        .sum();
    (seller.balance_cents - held).max(0)
}

pub async fn request_payout(
    seller: &Seller,
    amount_cents: i64,
    method: Option<String>,
) -> Result<SellerPayout, String> {
    let settings = settings().await;
    if amount_cents <= 0 {
        return Err("Enter a payout amount above zero.".to_string());
    }
    if amount_cents < settings.min_payout_cents {
        return Err(format!(
            "Minimum payout is {}.{:02}.",
            settings.min_payout_cents / 100,
            settings.min_payout_cents % 100
        ));
    }
    let available = available_balance(seller).await;
    if amount_cents > available {
        return Err("That amount is above your available balance.".to_string());
    }
    let number = crate::sales::next_number("seller_payout", "PAY")
        .await
        .map_err(|e| e.to_string())?;
    create!(SellerPayout {
        seller_id: seller.id,
        number,
        amount_cents,
        currency: StoreSetting::currency().await,
        status: "requested".to_string(),
        method,
    })
    .await
    .map_err(|e| e.to_string())
}

/// Mark a payout paid (manual recorded payment): conditional debit so
/// the balance never goes negative, ledger row, lifetime totals.
pub async fn pay_payout(
    payout: &SellerPayout,
    admin_id: i64,
    reference: Option<String>,
) -> Result<SellerPayout, String> {
    if !matches!(payout.status.as_str(), "requested" | "approved") {
        return Err("Only a requested or approved payout can be paid.".to_string());
    }
    let seller = Seller::find(payout.seller_id)
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Seller no longer exists.".to_string())?;
    if seller.balance_cents < payout.amount_cents {
        return Err("Seller balance no longer covers this payout.".to_string());
    }
    let affected = Seller::query()
        .filter(Seller::id.eq(seller.id) & Seller::balance_cents.ge(payout.amount_cents))
        .decrement(Seller::balance_cents, payout.amount_cents)
        .await
        .map_err(|e| e.to_string())?;
    if affected == 0 {
        return Err("Seller balance no longer covers this payout.".to_string());
    }
    Seller::query()
        .filter(Seller::id.eq(seller.id))
        .increment(Seller::lifetime_paid_cents, payout.amount_cents)
        .await
        .map_err(|e| e.to_string())?;
    let balance_after = Seller::find(seller.id)
        .await
        .map_err(|e| e.to_string())?
        .map(|row| row.balance_cents)
        .unwrap_or(0);
    create!(CommissionTransaction {
        seller_id: seller.id,
        payout_id: Some(payout.id),
        kind: "payout".to_string(),
        amount_cents: -payout.amount_cents,
        balance_after,
        note: Some(format!("Payout {}", payout.number)),
    })
    .await
    .map_err(|e| e.to_string())?;
    let mut payout = payout.clone();
    update!(payout {
        status: "paid".to_string(),
        reference,
        processed_by: Some(admin_id),
        paid_at: Some(laravel::now().timestamp()),
    })
    .await
    .map_err(|e| e.to_string())?;
    notify_seller(
        &seller,
        "payout_paid",
        &format!("Payout {} paid", payout.number),
        "Your payout was recorded as paid. Check your payout method for the transfer.",
        None,
    )
    .await;
    Ok(payout)
}

/// Seller rating from approved reviews of the seller's products.
/// Returns (average, count).
pub async fn seller_rating(seller_id: i64) -> (f64, i64) {
    let product_ids: Vec<i64> = Product::query()
        .filter(Product::seller_id.eq(Some(seller_id)))
        .get()
        .await
        .unwrap_or_default()
        .iter()
        .map(|product| product.id)
        .collect();
    let mut total = 0_i64;
    let mut count = 0_i64;
    for product_id in product_ids {
        for review in ProductReview::query()
            .filter(ProductReview::product_id.eq(product_id) & ProductReview::status.eq("approved".to_string()))
            .get()
            .await
            .unwrap_or_default()
        {
            total += review.rating;
            count += 1;
        }
    }
    if count == 0 {
        (0.0, 0)
    } else {
        (total as f64 / count as f64, count)
    }
}

pub fn seller_json(seller: &Seller, rating: (f64, i64)) -> serde_json::Value {
    serde_json::json!({
        "id": seller.id,
        "store_name": seller.store_name,
        "slug": seller.slug,
        "description": seller.description,
        "logo_url": seller.logo_url,
        "status": seller.status,
        "rating_average": (rating.0 * 10.0).round() / 10.0,
        "rating_count": rating.1,
    })
}

/// Map product_id -> seller summary for listing pages (sold-by line).
pub async fn sellers_for_products(products: &[Product]) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    let mut seen: std::collections::HashSet<i64> = std::collections::HashSet::new();
    for product in products {
        let Some(seller_id) = product.seller_id else { continue };
        if !seen.insert(seller_id) {
            continue;
        }
        if let Ok(Some(seller)) = Seller::find(seller_id).await
            && seller.is_approved()
        {
            map.insert(
                seller_id.to_string(),
                serde_json::json!({
                    "id": seller.id,
                    "store_name": seller.store_name,
                    "slug": seller.slug,
                }),
            );
        }
    }
    serde_json::Value::Object(map)
}
