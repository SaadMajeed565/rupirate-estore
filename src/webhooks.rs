//! Outgoing webhooks (Phase 5a).
//!
//! Signing (HMAC-SHA256, fresh timestamp per attempt, stable delivery
//! id), bounded retries with backoff, the SSRF destination policy and
//! transport come from the rupirate facade `webhook` feature. Only the
//! store domain lives here: endpoint records, event selection, payload
//! snapshots, the durable delivery log and the queued delivery job.

use laravel::model::create;
use serde_json::{Value, json};

use crate::jobs::DeliverWebhook;
use crate::models::{Order, OrderItem, Product, User, WebhookDelivery, WebhookEndpoint};

pub use crate::models::WEBHOOK_EVENTS;

/// Queue one delivery per active endpoint subscribed to `event`.
/// Best-effort: a webhook problem never fails the store action that
/// raised the event; failures land on the delivery row instead.
pub async fn dispatch_event(event: &str, data: Value) {
    if let Err(error) = dispatch_event_inner(event, data).await {
        tracing::error!(%error, event, "Failed to queue webhook deliveries");
    }
}

async fn dispatch_event_inner(event: &str, data: Value) -> laravel::Result<()> {
    let endpoints = WebhookEndpoint::query()
        .filter(WebhookEndpoint::is_active.eq(true))
        .get()
        .await?;
    for endpoint in endpoints.into_iter().filter(|endpoint| endpoint.subscribes_to(event)) {
        queue_delivery(&endpoint, event, data.clone()).await?;
    }
    Ok(())
}

/// Create the durable delivery row and queue its job. Also used by the
/// admin test ping (event `webhook.test`, not subscribable).
pub async fn queue_delivery(endpoint: &WebhookEndpoint, event: &str, data: Value) -> laravel::Result<WebhookDelivery> {
    let delivery_id = format!("dlv_{}", laravel::str::random(24));
    let payload = json!({
        "id": delivery_id,
        "event": event,
        "created_at": laravel::now().to_string(),
        "data": data,
    });
    let delivery = create!(WebhookDelivery {
        webhook_endpoint_id: endpoint.id,
        delivery_id,
        event: event.to_string(),
        payload: payload.to_string(),
        status: "queued".to_string(),
    })
    .await?;
    DeliverWebhook {
        delivery_id: delivery.id,
    }
    .dispatch()
    .await?;
    Ok(delivery)
}

pub fn order_payload(order: &Order, items: &[OrderItem]) -> Value {
    json!({
        "order": {
            "id": order.id,
            "number": order.number,
            "user_id": order.user_id,
            "customer_name": order.customer_name,
            "customer_email": order.customer_email,
            "status": order.status,
            "payment_status": order.payment_status,
            "currency": order.currency,
            "subtotal_cents": order.subtotal_cents,
            "shipping_cents": order.shipping_cents,
            "discount_cents": order.discount_cents,
            "rule_discount_cents": order.rule_discount_cents,
            "tax_cents": order.tax_cents,
            "total_cents": order.total_cents,
            "coupon_code": order.coupon_code,
            "shipping_method_code": order.shipping_method_code,
            "payment_method_code": order.payment_method_code,
            "paid_at": order.paid_at.as_ref().map(|at| at.to_string()),
            "items": items.iter().map(|item| json!({
                "id": item.id,
                "product_id": item.product_id,
                "product_name": item.product_name,
                "variant_id": item.variant_id,
                "variant_name": item.variant_name,
                "sku": item.sku,
                "quantity": item.quantity,
                "unit_price_cents": item.unit_price_cents,
                "line_total_cents": item.line_total_cents,
                "tax_cents": item.tax_cents,
            })).collect::<Vec<_>>(),
        }
    })
}

pub async fn dispatch_order_event(event: &str, order: &Order) {
    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .order_by(OrderItem::id.asc())
        .get()
        .await
        .unwrap_or_default();
    dispatch_event(event, order_payload(order, &items)).await;
}

/// Order event with an extra snapshot (shipment, refund) alongside.
pub async fn dispatch_order_event_extra(event: &str, order: &Order, key: &str, extra: Value) {
    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .order_by(OrderItem::id.asc())
        .get()
        .await
        .unwrap_or_default();
    let mut payload = order_payload(order, &items);
    if let Some(object) = payload.as_object_mut() {
        object.insert(key.to_string(), extra);
    }
    dispatch_event(event, payload).await;
}

pub fn product_payload(product: &Product) -> Value {
    json!({
        "product": {
            "id": product.id,
            "category_id": product.category_id,
            "brand_id": product.brand_id,
            "product_type": product.product_type,
            "name": product.name,
            "slug": product.slug,
            "price_cents": product.price_cents,
            "compare_at_price_cents": product.compare_at_price_cents,
            "stock": product.stock,
            "sku": product.sku,
            "is_featured": product.is_featured,
            "is_active": product.is_active,
        }
    })
}

pub fn customer_payload(user: &User) -> Value {
    json!({
        "customer": {
            "id": user.id,
            "name": user.name,
            "email": user.email,
            "phone": user.phone,
            "role": user.role,
            "customer_group_id": user.customer_group_id,
        }
    })
}
