use laravel::model::{create, update};

use crate::models::{
    CartItem, Coupon, DownloadEntitlement, Order, OrderItem, Product, ProductComponent, ProductDownload, ProductVariant,
};

/// Release the stock and coupon usage reserved by an unpaid order, once. Returns whether the
/// reservation was released by this call.
pub async fn release_order_reservation(order_id: i64, status: &str, payment_status: &str) -> laravel::Result<bool> {
    release_order_reservation_as(order_id, status, payment_status, "released").await
}

pub async fn release_order_reservation_as(
    order_id: i64,
    status: &str,
    payment_status: &str,
    reservation_status: &str,
) -> laravel::Result<bool> {
    let next_status = status.to_string();
    let next_payment_status = payment_status.to_string();

    let affected = Order::query()
        .filter(Order::id.eq(order_id) & Order::stock_released.eq(false))
        .update()
        .stock_released(true)
        .status(next_status)
        .payment_status(next_payment_status)
        .await?;
    if affected == 0 {
        return Ok(false);
    }

    let released = crate::inventory::release_order(order_id, reservation_status).await?;
    let items = if released == 0 {
        // Pre-inventory order: stock was decremented directly, restore it.
        OrderItem::query()
            .filter(OrderItem::order_id.eq(order_id))
            .get()
            .await?
    } else {
        Vec::new()
    };
    for item in items {
        if let Some(variant_id) = item.variant_id {
            ProductVariant::query()
                .filter(ProductVariant::id.eq(variant_id))
                .increment(ProductVariant::stock, item.quantity)
                .await?;
            continue;
        }
        let Some(product_id) = item.product_id else {
            continue;
        };
        let Some(product) = Product::find(product_id).await? else {
            continue;
        };
        match product.product_type.as_str() {
            "virtual" | "downloadable" | "booking" | "gift_card" => {}
            "bundle" => {
                let components = ProductComponent::query()
                    .filter(
                        ProductComponent::product_id.eq(product_id) & ProductComponent::kind.eq("bundle".to_string()),
                    )
                    .get()
                    .await?;
                for component in components {
                    Product::query()
                        .filter(Product::id.eq(component.component_product_id))
                        .increment(Product::stock, component.quantity * item.quantity)
                        .await?;
                }
            }
            _ => {
                Product::query()
                    .filter(Product::id.eq(product_id))
                    .increment(Product::stock, item.quantity)
                    .await?;
            }
        }
    }

    let _ = crate::sales::record_history(
        order_id,
        None,
        "status",
        Some(status.to_string()),
        Some(payment_status.to_string()),
        Some("Order reservation released.".to_string()),
        true,
    )
    .await;

    // Phase 6a: releasing an order frees its booking seats and gives
    // back any gift-card balance it redeemed (once — this function is
    // already guarded by the stock_released flip).
    let _ = crate::extensions::cancel_bookings_for_order(order_id).await;
    if let Some(order) = Order::find(order_id).await? {
        let _ = crate::extensions::restore_gift_card_for_order(&order).await;
        // Phase 6b: redeemed points come back, earned points reverse.
        let _ = crate::b2b::reverse_for_cancelled_order(&order).await;
    }

    if let Some(order) = Order::find(order_id).await?
        && let Some(code) = order.coupon_code
    {
        Coupon::query()
            .filter(Coupon::code.eq(code) & Coupon::used_count.gt(0))
            .decrement(Coupon::used_count, 1)
            .await?;
    }

    Ok(true)
}

/// Mark an order paid, moving a pending order to processing and recording the payment intent.
pub async fn mark_order_paid(order_id: i64, payment_intent_id: Option<&str>) -> laravel::Result<Option<Order>> {
    let Some(mut order) = Order::find(order_id).await? else {
        return Ok(None);
    };

    // A company order awaiting approval cannot be paid yet.
    if order.approval_status == "pending" {
        return Ok(Some(order));
    }

    // The admin order form sets payment_status before calling this, so
    // a missing paid_at also counts as the unpaid -> paid transition.
    let newly_paid = order.payment_status != "paid" || order.paid_at.is_none();
    if newly_paid {
        let next_payment_status = "paid".to_string();
        let next_status = if order.status == "pending" {
            "processing".to_string()
        } else {
            order.status.clone()
        };
        update!(order {
            payment_status: next_payment_status,
            status: next_status,
            paid_at: laravel::now(),
        })
        .await?;
    }

    crate::inventory::deduct_order(order.id).await?;
    grant_download_entitlements(order.id).await?;
    // Phase 6a: payment confirms booking seats and issues gift cards
    // bought on the order (both idempotent).
    let _ = crate::extensions::confirm_bookings_for_order(order.id).await;
    let _ = crate::extensions::issue_gift_cards_for_order(&order).await;
    // Phase 6b: loyalty points earn on payment (idempotent).
    let _ = crate::b2b::earn_for_order(&order).await;
    // Phase 6c: seller commissions credit on payment (idempotent).
    let _ = crate::marketplace::on_order_paid(&order).await;
    crate::sales::record_payment(&order, payment_intent_id).await?;

    if let Some(payment_intent_id) = payment_intent_id
        && order.stripe_payment_intent_id.as_deref() != Some(payment_intent_id)
    {
        let stripe_payment_intent_id = payment_intent_id.to_string();
        update!(order {
            stripe_payment_intent_id
        })
        .await?;
    }

    if newly_paid {
        crate::webhooks::dispatch_order_event("order.paid", &order).await;
    }

    Ok(Some(order))
}

/// Put the items of an order back into a cart after a failed checkout session.
pub async fn restore_cart_from_order(order_id: i64, cart_id: i64) -> laravel::Result<()> {
    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order_id))
        .get()
        .await?;

    for item in items {
        let Some(product_id) = item.product_id else {
            continue;
        };
        let Some(product) = Product::find(product_id).await? else {
            continue;
        };
        let variant = match item.variant_id {
            Some(variant_id) => {
                ProductVariant::query()
                    .filter(ProductVariant::id.eq(variant_id) & ProductVariant::product_id.eq(product_id))
                    .first()
                    .await?
            }
            None => None,
        };
        if item.variant_id.is_some() && variant.is_none() {
            continue;
        }
        let available_stock = crate::http::handlers::cart::available_stock(&product, variant.as_ref()).await?;
        let variant_unavailable = variant.as_ref().map(|variant| !variant.is_active).unwrap_or(false);
        if !product.is_active || variant_unavailable || available_stock <= 0 {
            continue;
        }
        let price = variant
            .as_ref()
            .map(|variant| variant.price_cents)
            .unwrap_or(product.price_cents);
        let variant_id = variant.as_ref().map(|variant| variant.id);
        let variant_name = variant.as_ref().map(|variant| variant.name.clone());

        let mut existing_query =
            CartItem::query().filter(CartItem::cart_id.eq(cart_id) & CartItem::product_id.eq(product_id));
        existing_query = match variant_id {
            Some(id) => existing_query.filter(CartItem::variant_id.eq(id)),
            None => existing_query.filter(CartItem::variant_id.is_null()),
        };
        let existing = existing_query.first().await?;
        if let Some(mut cart_item) = existing {
            let quantity = (cart_item.quantity + item.quantity).min(available_stock);
            update!(cart_item {
                quantity,
                unit_price_cents: price,
                variant_name: variant_name.clone(),
            })
            .await?;
        } else {
            let quantity = item.quantity.min(available_stock);
            let _ = create!(CartItem {
                cart_id,
                product_id,
                variant_id,
                variant_name,
                quantity,
                unit_price_cents: price,
            })
            .await?;
        }
    }

    Ok(())
}

/// Create download entitlements for every downloadable item on an order.
/// Idempotent per order item + file, so payment webhooks and admin updates
/// can call it repeatedly without duplicating access.
pub async fn grant_download_entitlements(order_id: i64) -> laravel::Result<usize> {
    let Some(order) = Order::find(order_id).await? else {
        return Ok(0);
    };
    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order_id))
        .get()
        .await?;
    let mut granted = 0;
    for item in items {
        let Some(product_id) = item.product_id else {
            continue;
        };
        let Some(product) = Product::find(product_id).await? else {
            continue;
        };
        if product.product_type != "downloadable" {
            continue;
        }
        let downloads = ProductDownload::query()
            .filter(ProductDownload::product_id.eq(product_id))
            .order_by(ProductDownload::position.asc())
            .get()
            .await?;
        for download in downloads {
            let existing = DownloadEntitlement::query()
                .filter(
                    DownloadEntitlement::order_item_id.eq(Some(item.id))
                        & DownloadEntitlement::product_download_id.eq(Some(download.id)),
                )
                .exists()
                .await?;
            if existing {
                continue;
            }
            let _ = create!(DownloadEntitlement {
                order_id,
                order_item_id: Some(item.id),
                user_id: order.user_id,
                customer_email: order.customer_email.clone(),
                product_id: Some(product_id),
                product_download_id: Some(download.id),
                name: download.name.clone(),
                url: download.url.clone(),
                downloads_limit: download.downloads_limit.map(|limit| limit * item.quantity.max(1)),
                downloads_used: 0_i64,
            })
            .await?;
            granted += 1;
        }
    }
    Ok(granted)
}
