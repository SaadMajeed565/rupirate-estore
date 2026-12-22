//! Admin inventory: sources (warehouses) with optional channel
//! assignment, per-source stock grid, adjustments, transfers, the
//! movement ledger and the low-stock list. Domain logic lives in
//! `crate::inventory`.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::http::handlers::admin::ensure_permission;
use crate::inventory::{self, Pool};
use crate::models::{
    Channel, InventoryItem, InventorySource, InventorySourceChannel, Product, ProductVariant, StockMovement, User,
};

fn clean(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

#[laravel::input]
#[validate(authenticated)]
pub struct SourceForm {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, max_length(100))]
    pub code: String,
    #[validate(max_length(2000))]
    pub address: Option<String>,
    #[validate(max_length(2))]
    pub country: Option<String>,
    #[serde(default)]
    pub priority: i64,
    #[serde(default)]
    pub is_default: bool,
    #[serde(default)]
    pub is_active: bool,
    #[serde(default)]
    pub channel_ids: Vec<i64>,
}

async fn sync_source_channels(source_id: i64, channel_ids: Vec<i64>) -> laravel::Result<()> {
    InventorySourceChannel::query()
        .filter(InventorySourceChannel::inventory_source_id.eq(source_id))
        .delete()
        .await?;
    let mut seen = std::collections::HashSet::new();
    for channel_id in channel_ids {
        if seen.insert(channel_id) && Channel::find(channel_id).await?.is_some() {
            let _ = create!(InventorySourceChannel {
                inventory_source_id: source_id,
                channel_id,
            })
            .await?;
        }
    }
    Ok(())
}

async fn make_only_default(source_id: i64) -> laravel::Result<()> {
    InventorySource::query()
        .filter(InventorySource::id.ne(source_id) & InventorySource::is_default.eq(true))
        .update()
        .is_default(false)
        .await?;
    Ok(())
}

async fn channels() -> Vec<Channel> {
    Channel::query()
        .order_by(Channel::name.asc())
        .get()
        .await
        .unwrap_or_default()
}

#[laravel::query]
pub struct InventoryQuery {
    #[validate(max_length(32))]
    pub tab: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<InventoryQuery>,
) -> laravel::Result<Page> {
    let tab = query
        .tab
        .as_deref()
        .filter(|tab| ["sources", "movements"].contains(tab))
        .unwrap_or("stock");
    ensure_permission(&user, "inventory.manage").await?;
    let _ = inventory::ensure_default_source().await;
    let sources = InventorySource::query()
        .order_by(InventorySource::priority.asc())
        .order_by(InventorySource::id.asc())
        .get()
        .await
        .unwrap_or_default();
    let assignments = InventorySourceChannel::query().get().await.unwrap_or_default();

    // Stock grid: one row per product/variant pool with per-source cells.
    let products = Product::query()
        .order_by(Product::name.asc())
        .get()
        .await
        .unwrap_or_default();
    let mut rows = Vec::new();
    for product in &products {
        if matches!(product.product_type.as_str(), "virtual" | "downloadable" | "grouped") {
            continue;
        }
        let variants = if product.is_configurable() {
            ProductVariant::query()
                .filter(ProductVariant::product_id.eq(product.id))
                .order_by(ProductVariant::position.asc())
                .get()
                .await
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let pools: Vec<(Option<&ProductVariant>, Pool)> = if variants.is_empty() {
            vec![(None, Pool::product(product.id))]
        } else {
            variants
                .iter()
                .map(|variant| (Some(variant), Pool::variant(product.id, variant.id)))
                .collect()
        };
        for (variant, pool) in pools {
            let items = inventory::ensure_pool(pool).await.unwrap_or_default();
            let cells: Vec<serde_json::Value> = sources
                .iter()
                .map(|source| {
                    let item = items.iter().find(|item| item.inventory_source_id == source.id);
                    json!({
                        "source_id": source.id,
                        "quantity": item.map(|item| item.quantity).unwrap_or(0),
                        "reserved": item.map(|item| item.reserved).unwrap_or(0),
                        "available": item.map(|item| item.available()).unwrap_or(0),
                    })
                })
                .collect();
            rows.push(json!({
                "product_id": product.id,
                "product_name": product.name,
                "slug": product.slug,
                "sku": variant.and_then(|v| v.sku.clone()).or_else(|| product.sku.clone()),
                "variant_id": variant.map(|v| v.id),
                "variant_name": variant.map(|v| v.name.clone()),
                "available": items.iter().map(|item| item.available()).sum::<i64>(),
                "threshold": product.low_stock_threshold,
                "backorder_policy": product.backorder_policy,
                "cells": cells,
            }));
        }
    }

    let low_stock: Vec<serde_json::Value> = inventory::low_stock_pools()
        .await
        .into_iter()
        .map(|(product, variant, available)| {
            json!({
                "product_id": product.id,
                "product_name": product.name,
                "slug": product.slug,
                "variant_name": variant.as_ref().map(|v| v.name.clone()),
                "available": available,
                "threshold": product.low_stock_threshold,
            })
        })
        .collect();

    let movements = StockMovement::query()
        .order_by(StockMovement::id.desc())
        .paginate(25)
        .await?
        .with_query_string();
    let source_channels: Vec<serde_json::Value> = sources
        .iter()
        .map(|source| {
            json!({
                "source_id": source.id,
                "channel_ids": assignments.iter()
                    .filter(|row| row.inventory_source_id == source.id)
                    .map(|row| row.channel_id)
                    .collect::<Vec<_>>(),
            })
        })
        .collect();

    Ok(inertia::render(
        "Admin/Inventory/Index",
        props! {
            tab => tab,
            sources,
            channels => channels().await,
            sourceChannels => source_channels,
            rows,
            lowStock => low_stock,
            movements,
        },
    ))
}

pub async fn sources_create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "inventory.manage").await?;
    Ok(inertia::render(
        "Admin/Inventory/Create",
        props! { channels => channels().await },
    ))
}

pub async fn sources_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<SourceForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "inventory.manage").await?;
    if InventorySource::query()
        .filter(InventorySource::code.eq(input.code.clone()))
        .exists()
        .await?
    {
        invalid!(code => "An inventory source with this code already exists.");
    }
    let channel_ids = input.channel_ids.clone();
    let is_default = input.is_default;
    let source = create!(InventorySource {
        name: input.name,
        code: input.code,
        address: clean(input.address),
        country: clean(input.country).map(|country| country.to_uppercase()),
        priority: input.priority,
        is_default,
        is_active: input.is_active,
    })
    .await?;
    if is_default {
        make_only_default(source.id).await?;
    }
    sync_source_channels(source.id, channel_ids).await?;
    Ok(Redirect::to("/admin/inventory?tab=sources").with("status", "Inventory source created."))
}

pub async fn sources_edit(Authenticated(user): Authenticated<User>, source: InventorySource) -> laravel::Result<Page> {
    ensure_permission(&user, "inventory.manage").await?;
    let channel_ids: Vec<i64> = InventorySourceChannel::query()
        .filter(InventorySourceChannel::inventory_source_id.eq(source.id))
        .get()
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|row| row.channel_id)
        .collect();
    Ok(inertia::render(
        "Admin/Inventory/Edit",
        props! { source, channels => channels().await, channelIds => channel_ids },
    ))
}

pub async fn sources_update(
    Authenticated(user): Authenticated<User>,
    mut source: InventorySource,
    Valid(input): Valid<SourceForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "inventory.manage").await?;
    if InventorySource::query()
        .filter(InventorySource::code.eq(input.code.clone()) & InventorySource::id.ne(source.id))
        .exists()
        .await?
    {
        invalid!(code => "An inventory source with this code already exists.");
    }
    let channel_ids = input.channel_ids.clone();
    let name = input.name;
    let code = input.code;
    let address = clean(input.address);
    let country = clean(input.country).map(|country| country.to_uppercase());
    let priority = input.priority;
    let is_default = input.is_default;
    let is_active = input.is_active;
    let source_id = source.id;
    laravel::model::update!(source {
        name,
        code,
        address,
        country,
        priority,
        is_default,
        is_active
    })
    .await?;
    if is_default {
        make_only_default(source_id).await?;
    }
    sync_source_channels(source_id, channel_ids).await?;
    Ok(Redirect::to("/admin/inventory?tab=sources").with("status", "Inventory source updated."))
}

pub async fn sources_destroy(
    Authenticated(user): Authenticated<User>,
    source: InventorySource,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "inventory.manage").await?;
    if source.is_default {
        return Ok(Redirect::to("/admin/inventory?tab=sources").with(
            "status",
            "The default source cannot be deleted; make another source default first.",
        ));
    }
    let reserved = InventoryItem::query()
        .filter(InventoryItem::inventory_source_id.eq(source.id) & InventoryItem::reserved.gt(0))
        .exists()
        .await?;
    if reserved {
        return Ok(Redirect::to("/admin/inventory?tab=sources").with(
            "status",
            "This source holds reserved stock for open orders; release those orders first.",
        ));
    }
    // Move on-hand units to the default source so totals never vanish.
    let default = inventory::ensure_default_source().await?;
    let items = InventoryItem::query()
        .filter(InventoryItem::inventory_source_id.eq(source.id))
        .get()
        .await
        .unwrap_or_default();
    for item in items {
        let pool = Pool {
            product_id: item.product_id,
            variant_id: item.variant_id,
        };
        if item.quantity != 0 {
            inventory::adjust(
                default.id,
                pool,
                item.quantity,
                Some(format!("source {} deleted", source.code)),
            )
            .await?;
        }
    }
    source.delete().await?;
    Ok(Redirect::to("/admin/inventory?tab=sources")
        .with("status", "Inventory source deleted; stock moved to the default source."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct AdjustForm {
    #[validate(required, exists(InventorySource::id))]
    pub inventory_source_id: i64,
    #[validate(required, exists(Product::id))]
    pub product_id: i64,
    pub variant_id: Option<i64>,
    /// Exact on-hand quantity to set, or a signed delta when `mode` is delta.
    #[validate(required)]
    pub quantity: i64,
    #[serde(default)]
    #[validate(one_of(["set", "delta"]))]
    pub mode: Option<String>,
    #[validate(max_length(255))]
    pub reason: Option<String>,
}

pub async fn adjust(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<AdjustForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "inventory.manage").await?;
    let pool = Pool {
        product_id: input.product_id,
        variant_id: input.variant_id,
    };
    let reason = clean(input.reason).or_else(|| Some("manual adjustment".to_string()));
    if input.mode.as_deref() == Some("delta") {
        inventory::adjust(input.inventory_source_id, pool, input.quantity, reason).await?;
    } else {
        if input.quantity < 0 {
            invalid!(quantity => "Quantity cannot be negative.");
        }
        inventory::set_quantity(input.inventory_source_id, pool, input.quantity, reason).await?;
    }
    Ok(Redirect::to("/admin/inventory?tab=stock").with("status", "Stock adjusted."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct TransferForm {
    #[validate(required, exists(InventorySource::id))]
    pub from_source_id: i64,
    #[validate(required, exists(InventorySource::id))]
    pub to_source_id: i64,
    #[validate(required, exists(Product::id))]
    pub product_id: i64,
    pub variant_id: Option<i64>,
    #[validate(required, min_value(1))]
    pub quantity: i64,
}

pub async fn transfer(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<TransferForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "inventory.manage").await?;
    let pool = Pool {
        product_id: input.product_id,
        variant_id: input.variant_id,
    };
    let moved = inventory::transfer(pool, input.from_source_id, input.to_source_id, input.quantity).await?;
    Ok(Redirect::to("/admin/inventory?tab=stock").with(
        "status",
        if moved {
            "Stock transferred."
        } else {
            "Transfer failed: not enough available stock at the origin source."
        },
    ))
}
