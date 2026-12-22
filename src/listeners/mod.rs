use laravel::event::{Event, listener};
use rupirate::cashier::{WebhookEvent, WebhookReceived};
use serde_json::Value as Json;

use crate::models::Order;
use crate::orders::{mark_order_paid, release_order_reservation};

#[listener]
pub async fn handle_stripe_webhook(event: Event<WebhookReceived>) -> laravel::Result<()> {
    match &event.event {
        WebhookEvent::CheckoutSessionCompleted(session) => {
            let order_id = session
                .metadata
                .get("order_id")
                .and_then(|value| value.parse::<i64>().ok());
            handle_checkout_paid(order_id, Some(&session.id), None).await?;
        }
        WebhookEvent::Unknown { kind, object } => match kind.as_str() {
            "checkout.session.async_payment_succeeded" => {
                let order_id = metadata_order_id(object);
                let session_id = object.get("id").and_then(Json::as_str);
                let payment_intent = object.get("payment_intent").and_then(Json::as_str);
                handle_checkout_paid(order_id, session_id, payment_intent).await?;
            }
            "payment_intent.succeeded" => {
                let order_id = metadata_order_id(object);
                let payment_intent = object.get("id").and_then(Json::as_str);
                handle_checkout_paid(order_id, None, payment_intent).await?;
            }
            "checkout.session.async_payment_failed" | "checkout.session.expired" => {
                let order_id = metadata_order_id(object);
                let session_id = object.get("id").and_then(Json::as_str);
                handle_checkout_failed(order_id, session_id).await?;
            }
            "payment_intent.payment_failed" => {
                let order_id = metadata_order_id(object);
                let payment_intent = object.get("id").and_then(Json::as_str);
                handle_payment_intent_failed(order_id, payment_intent).await?;
            }
            _ => {}
        },
        _ => {}
    }

    Ok(())
}

async fn handle_checkout_paid(
    order_id: Option<i64>,
    session_id: Option<&str>,
    payment_intent: Option<&str>,
) -> laravel::Result<()> {
    let Some(order) = find_order(order_id, session_id, payment_intent).await? else {
        tracing::warn!(?order_id, ?session_id, "Stripe webhook did not match a local order");
        return Ok(());
    };

    if order.payment_status == "paid" {
        if let Some(pi) = payment_intent
            && order.stripe_payment_intent_id.as_deref() != Some(pi)
        {
            let _ = mark_order_paid(order.id, Some(pi)).await?;
        }
        maybe_send_confirmation(order.id).await;
        return Ok(());
    }

    let _ = mark_order_paid(order.id, payment_intent).await?;
    maybe_send_confirmation(order.id).await;
    Ok(())
}

async fn handle_checkout_failed(order_id: Option<i64>, session_id: Option<&str>) -> laravel::Result<()> {
    let Some(order) = find_order(order_id, session_id, None).await? else {
        tracing::warn!(
            ?order_id,
            ?session_id,
            "Stripe failure webhook did not match a local order"
        );
        return Ok(());
    };

    if order.payment_status == "paid" || order.stock_released {
        return Ok(());
    }

    release_order_reservation(order.id, "cancelled", "failed").await?;
    Ok(())
}

async fn handle_payment_intent_failed(order_id: Option<i64>, payment_intent: Option<&str>) -> laravel::Result<()> {
    let Some(order) = find_order(order_id, None, payment_intent).await? else {
        tracing::warn!(
            ?order_id,
            ?payment_intent,
            "Stripe payment_intent failure did not match a local order"
        );
        return Ok(());
    };

    if order.payment_status == "paid" || order.stock_released {
        return Ok(());
    }

    release_order_reservation(order.id, "cancelled", "failed").await?;
    Ok(())
}

async fn find_order(
    order_id: Option<i64>,
    session_id: Option<&str>,
    payment_intent: Option<&str>,
) -> laravel::Result<Option<Order>> {
    if let Some(order_id) = order_id
        && let Some(order) = Order::find(order_id).await?
    {
        return Ok(Some(order));
    }

    if let Some(session_id) = session_id
        && let Some(order) = Order::query()
            .filter(Order::stripe_checkout_session_id.eq(session_id.to_string()))
            .first()
            .await?
    {
        return Ok(Some(order));
    }

    if let Some(payment_intent) = payment_intent
        && let Some(order) = Order::query()
            .filter(Order::stripe_payment_intent_id.eq(payment_intent.to_string()))
            .first()
            .await?
    {
        return Ok(Some(order));
    }

    Ok(None)
}

fn metadata_order_id(object: &Json) -> Option<i64> {
    object
        .get("metadata")
        .and_then(|metadata| metadata.get("order_id"))
        .and_then(Json::as_str)
        .and_then(|value| value.parse::<i64>().ok())
}

async fn maybe_send_confirmation(order_id: i64) {
    if let Err(error) = crate::mail::send_order_confirmation(order_id).await {
        tracing::error!(order_id, %error, "Failed to send order confirmation email from webhook");
        laravel::report(error);
    }
}
