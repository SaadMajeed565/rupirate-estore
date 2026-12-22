use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::admin::ensure_permission;
use crate::models::{Invoice, Order, ReturnRequest, Shipment, User};
use crate::sales::{self, ItemQuantity, NewRefund, NewShipment, ReturnUpdate};

#[laravel::input]
#[validate(authenticated)]
pub struct ItemQuantityInput {
    #[validate(required)]
    pub order_item_id: i64,
    #[serde(default)]
    pub quantity: i64,
}

fn quantities(items: &[ItemQuantityInput]) -> Vec<ItemQuantity> {
    items
        .iter()
        .map(|item| ItemQuantity {
            order_item_id: item.order_item_id,
            quantity: item.quantity,
        })
        .collect()
}

fn back(order_id: i64, message: &str) -> Redirect {
    Redirect::to(format!("/admin/orders/{order_id}")).with("status", message.to_string())
}

#[laravel::input]
#[validate(authenticated)]
pub struct InvoiceInput {
    #[serde(default)]
    pub send_email: bool,
}

pub async fn store_invoice(
    Authenticated(user): Authenticated<User>,
    order: Order,
    Valid(input): Valid<InvoiceInput>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "orders.manage").await?;
    let invoice = sales::ensure_invoice(&order).await?;
    if input.send_email {
        sales::email_invoice(&order, &invoice).await?;
    }
    Ok(back(order.id, &format!("Invoice {} ready.", invoice.number)))
}

pub async fn show_invoice(
    Authenticated(user): Authenticated<User>,
    order: Order,
    invoice: Invoice,
) -> laravel::Result<laravel::http::Response> {
    ensure_permission(&user, "orders.manage").await?;
    if invoice.order_id != order.id {
        laravel::abort!(404);
    }
    let html = sales::invoice_html(&order, &invoice).await?;
    Ok(laravel::http::Response::new(html)
        .with_header("Content-Type", "text/html; charset=utf-8")
        .with_header("Cache-Control", "private, no-store"))
}

pub async fn download_invoice(
    Authenticated(user): Authenticated<User>,
    order: Order,
    invoice: Invoice,
) -> laravel::Result<laravel::http::Response> {
    ensure_permission(&user, "orders.manage").await?;
    if invoice.order_id != order.id {
        laravel::abort!(404);
    }
    let bytes = sales::invoice_pdf(&order, &invoice).await?;
    Ok(laravel::http::Response::new(bytes)
        .with_header("Content-Type", "application/pdf")
        .with_header("Cache-Control", "private, no-store")
        .with_header(
            "Content-Disposition",
            format!("attachment; filename=\"{}.pdf\"", invoice.number),
        ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct ShipmentInput {
    #[validate(max_length(120))]
    pub carrier: Option<String>,
    #[validate(max_length(120))]
    pub tracking_number: Option<String>,
    #[validate(max_length(2000))]
    pub notes: Option<String>,
    #[serde(default)]
    pub mark_shipped: bool,
    #[serde(default)]
    pub items: Vec<ItemQuantityInput>,
}

pub async fn store_shipment(
    Authenticated(user): Authenticated<User>,
    order: Order,
    Valid(input): Valid<ShipmentInput>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "orders.manage").await?;
    match sales::create_shipment(
        &order,
        Some(user.id),
        NewShipment {
            seller_id: None,
            carrier: input.carrier,
            tracking_number: input.tracking_number,
            notes: input.notes,
            mark_shipped: input.mark_shipped,
            items: quantities(&input.items),
        },
    )
    .await
    {
        Ok(shipment) => Ok(back(order.id, &format!("Shipment {} created.", shipment.number))),
        Err(message) => invalid!(items => message),
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct ShipmentStatusInput {
    #[validate(required, one_of(["shipped", "delivered", "cancelled"]))]
    pub status: String,
    #[validate(max_length(120))]
    pub carrier: Option<String>,
    #[validate(max_length(120))]
    pub tracking_number: Option<String>,
}

pub async fn update_shipment(
    Authenticated(user): Authenticated<User>,
    order: Order,
    shipment: Shipment,
    Valid(input): Valid<ShipmentStatusInput>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "orders.manage").await?;
    if shipment.order_id != order.id {
        laravel::abort!(404);
    }
    match sales::update_shipment_status(
        &order,
        &shipment,
        Some(user.id),
        &input.status,
        input.carrier,
        input.tracking_number,
    )
    .await
    {
        Ok(shipment) => Ok(back(
            order.id,
            &format!("Shipment {} {}.", shipment.number, shipment.status),
        )),
        Err(message) => invalid!(status => message),
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct RefundInput {
    #[serde(default)]
    pub items: Vec<ItemQuantityInput>,
    #[serde(default)]
    #[validate(min_value(0))]
    pub shipping_cents: i64,
    #[serde(default)]
    #[validate(min_value(0))]
    pub tax_cents: i64,
    #[validate(max_length(500))]
    pub reason: Option<String>,
    #[serde(default)]
    pub restock: bool,
    pub inventory_source_id: Option<i64>,
}

pub async fn store_refund(
    Authenticated(user): Authenticated<User>,
    order: Order,
    Valid(input): Valid<RefundInput>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "orders.manage").await?;
    match sales::create_refund(
        &order,
        Some(user.id),
        NewRefund {
            items: quantities(&input.items),
            shipping_cents: input.shipping_cents,
            tax_cents: input.tax_cents,
            reason: input.reason,
            restock: input.restock,
            inventory_source_id: input.inventory_source_id,
            return_request_id: None,
        },
    )
    .await
    {
        Ok(refund) => Ok(back(order.id, &format!("Refund {} issued.", refund.number))),
        Err(message) => invalid!(items => message),
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct CommentInput {
    #[validate(required, max_length(2000))]
    pub comment: String,
    #[serde(default)]
    pub customer_visible: bool,
}

pub async fn store_comment(
    Authenticated(user): Authenticated<User>,
    order: Order,
    Valid(input): Valid<CommentInput>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "orders.manage").await?;
    sales::record_history(
        order.id,
        Some(user.id),
        "comment",
        Some(order.status.clone()),
        Some(order.payment_status.clone()),
        Some(input.comment.trim().to_string()),
        input.customer_visible,
    )
    .await?;
    Ok(back(order.id, "Comment added."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReturnStatusInput {
    #[validate(required, one_of(["approved", "rejected", "received", "refunded", "closed"]))]
    pub status: String,
    #[validate(max_length(2000))]
    pub admin_note: Option<String>,
    #[serde(default)]
    pub restock: bool,
    pub inventory_source_id: Option<i64>,
    #[serde(default)]
    #[validate(min_value(0))]
    pub refund_shipping_cents: i64,
    #[serde(default)]
    #[validate(min_value(0))]
    pub refund_tax_cents: i64,
}

pub async fn update_return(
    Authenticated(user): Authenticated<User>,
    order: Order,
    return_request: ReturnRequest,
    Valid(input): Valid<ReturnStatusInput>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "orders.manage").await?;
    if return_request.order_id != order.id {
        laravel::abort!(404);
    }
    match sales::update_return(
        &order,
        &return_request,
        Some(user.id),
        ReturnUpdate {
            status: input.status,
            admin_note: input.admin_note,
            restock: input.restock,
            inventory_source_id: input.inventory_source_id,
            refund_shipping_cents: input.refund_shipping_cents,
            refund_tax_cents: input.refund_tax_cents,
        },
    )
    .await
    {
        Ok(request) => Ok(back(
            order.id,
            &format!("Return {} {}.", request.number, request.status),
        )),
        Err(message) => invalid!(status => message),
    }
}
