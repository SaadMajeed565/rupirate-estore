use laravel::mail::{self, Mailable};
use laravel::model::update;
use laravel::url;
use serde::Serialize;

use crate::models::{Order, OrderItem};

#[derive(Serialize)]
pub struct OrderConfirmationItem {
    pub name: String,
    pub quantity: i64,
    pub unit_price: String,
    pub line_total: String,
}

#[derive(Mailable)]
#[mail(subject = "Order {order_number} confirmation")]
pub struct OrderConfirmation {
    pub order_number: String,
    pub customer_name: String,
    pub payment_note: String,
    pub items: Vec<OrderConfirmationItem>,
    pub subtotal: String,
    pub discount: Option<String>,
    pub shipping: String,
    pub total: String,
    pub shipping_address: String,
    pub order_url: String,
}

fn format_money(cents: i64, currency: &str) -> String {
    format!("{currency} {:.2}", cents as f64 / 100.0)
}

/// Send the order confirmation once. A failed send leaves `confirmation_sent_at` empty so the
/// next webhook retry can try again without duplicating a successful email.
pub async fn send_order_confirmation(order_id: i64) -> laravel::Result<()> {
    let Some(mut order) = Order::find(order_id).await? else {
        return Ok(());
    };
    if order.confirmation_sent_at.is_some() {
        return Ok(());
    }

    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .get()
        .await?;

    let order_url = if order.user_id.is_some() {
        url::to(&format!("/account/orders/{}", order.id))
    } else {
        url::to(&format!("/checkout/thanks?order={}", order.number))
    };

    let payment_note = if order.payment_status == "paid" {
        "Your payment has been received.".to_string()
    } else {
        "Your order has been received and is awaiting payment/confirmation.".to_string()
    };

    let mailable = OrderConfirmation {
        order_number: order.number.clone(),
        customer_name: order.customer_name.clone(),
        payment_note,
        items: items
            .iter()
            .map(|item| OrderConfirmationItem {
                name: item.product_name.clone(),
                quantity: item.quantity,
                unit_price: format_money(item.unit_price_cents, &order.currency),
                line_total: format_money(item.line_total_cents, &order.currency),
            })
            .collect(),
        subtotal: format_money(order.subtotal_cents, &order.currency),
        discount: (order.discount_cents > 0).then(|| format_money(order.discount_cents, &order.currency)),
        shipping: format_money(order.shipping_cents, &order.currency),
        total: format_money(order.total_cents, &order.currency),
        shipping_address: order.shipping_address.clone().unwrap_or_default(),
        order_url,
    };

    mail::to(&order.customer_email).send(mailable).await?;

    update!(order {
        confirmation_sent_at: laravel::now()
    })
    .await?;

    Ok(())
}
