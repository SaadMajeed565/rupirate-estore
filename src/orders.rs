use laravel::model::{create, update};

use crate::models::{CartItem, Coupon, Order, OrderItem, Product};

/// Release the stock and coupon usage reserved by an unpaid order, once. Returns whether the
/// reservation was released by this call.
pub async fn release_order_reservation(order_id: i64, status: &str, payment_status: &str) -> laravel::Result<bool> {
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

    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order_id))
        .get()
        .await?;
    for item in items {
        if let Some(product_id) = item.product_id {
            Product::query()
                .filter(Product::id.eq(product_id))
                .increment(Product::stock, item.quantity)
                .await?;
        }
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

    if order.payment_status != "paid" {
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

    if let Some(payment_intent_id) = payment_intent_id
        && order.stripe_payment_intent_id.as_deref() != Some(payment_intent_id)
    {
        let stripe_payment_intent_id = payment_intent_id.to_string();
        update!(order {
            stripe_payment_intent_id
        })
        .await?;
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
        if !product.is_active || product.stock <= 0 {
            continue;
        }

        let existing = CartItem::query()
            .filter(CartItem::cart_id.eq(cart_id) & CartItem::product_id.eq(product_id))
            .first()
            .await?;
        if let Some(mut cart_item) = existing {
            let quantity = (cart_item.quantity + item.quantity).min(product.stock);
            let price = product.price_cents;
            update!(cart_item {
                quantity,
                unit_price_cents: price,
            })
            .await?;
        } else {
            let quantity = item.quantity.min(product.stock);
            let _ = create!(CartItem {
                cart_id,
                product_id,
                quantity,
                unit_price_cents: product.price_cents,
            })
            .await?;
        }
    }

    Ok(())
}
