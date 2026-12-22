//! Sales operations: invoices, shipments, refunds, the payment
//! transaction ledger, order history/comments and RMA returns.
//!
//! Built-ins/packages first: customer email is framework mail
//! (`crate::mail`), invoice PDFs render through the rupirate facade
//! `pdf_printpdf` feature, admin audit entries go to rupirate
//! activitylog, and card payments stay on rupirate cashier (checked:
//! cashier 0.5 exposes checkout/webhooks/subscriptions but no refund
//! API, so Stripe refunds are recorded here as `manual_required`
//! until the package grows one). The facade `comments` package
//! (threaded, moderated, polymorphic) and `model_states` (typed
//! transitions) were checked and not adopted: order history needs a
//! customer-visibility flag tied to status snapshots, and order
//! status is derived from shipment/refund quantities rather than a
//! fixed transition graph, so both would duplicate store state.
//! Everything below is store domain logic in integer cents.

use laravel::model::{create, update};
use laravel::time::Timestamp;

use crate::inventory::{self, Pool};
use crate::models::{
    InventorySource, Invoice, InvoiceItem, Order, OrderHistory, OrderItem, PaymentTransaction, Product,
    ProductComponent, Refund, RefundItem, ReturnItem, ReturnRequest, SalesSequence, Shipment, ShipmentItem,
};

pub struct ItemQuantity {
    pub order_item_id: i64,
    pub quantity: i64,
}

fn clean(value: Option<String>) -> Option<String> {
    value.map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

/// Next value in a named document sequence (INV-000001, SHP-000001, ...).
pub async fn next_number(name: &str, prefix: &str) -> laravel::Result<String> {
    let existing = SalesSequence::query()
        .filter(SalesSequence::name.eq(name.to_string()))
        .first()
        .await?;
    let mut sequence = match existing {
        Some(sequence) => sequence,
        None => {
            create!(SalesSequence {
                name: name.to_string(),
                last_value: 0_i64,
            })
            .await?
        }
    };
    // Guarded increment; retry once if another request won the race.
    for _ in 0..3 {
        let next = sequence.last_value + 1;
        let affected = SalesSequence::query()
            .filter(SalesSequence::id.eq(sequence.id) & SalesSequence::last_value.eq(sequence.last_value))
            .update()
            .last_value(next)
            .await?;
        if affected == 1 {
            return Ok(format!("{prefix}-{next:06}"));
        }
        sequence = SalesSequence::find(sequence.id)
            .await?
            .ok_or_else(|| laravel::abort_with(500, "sales sequence vanished"))?;
    }
    Err(laravel::abort_with(500, "could not allocate a document number"))
}

pub async fn order_items(order_id: i64) -> laravel::Result<Vec<OrderItem>> {
    OrderItem::query()
        .filter(OrderItem::order_id.eq(order_id))
        .order_by(OrderItem::id.asc())
        .get()
        .await
}

pub async fn record_history(
    order_id: i64,
    user_id: Option<i64>,
    kind: &str,
    status: Option<String>,
    payment_status: Option<String>,
    comment: Option<String>,
    customer_visible: bool,
) -> laravel::Result<OrderHistory> {
    create!(OrderHistory {
        order_id,
        user_id,
        kind: kind.to_string(),
        status,
        payment_status,
        comment,
        customer_visible,
    })
    .await
}

async fn activity(user_id: Option<i64>, order_id: i64, description: &str, event: &str) {
    let logger = rupirate::activitylog::ActivityLogger::new("admin", 90, true);
    let mut entry = logger
        .log(description.to_string())
        .performed_on("order", order_id)
        .event(event.to_string());
    if let Some(user_id) = user_id {
        entry = entry.caused_by("user", user_id);
    }
    let _ = entry.save().await;
}

// ---------------------------------------------------------------- invoices

pub async fn invoice_for_order(order_id: i64) -> laravel::Result<Option<Invoice>> {
    Invoice::query()
        .filter(Invoice::order_id.eq(order_id))
        .order_by(Invoice::id.asc())
        .first()
        .await
}

/// Create the order's invoice if it does not exist yet (one invoice per
/// order; partial invoicing is not modelled). Snapshots line items, tax
/// and shipping from the order so later catalog edits cannot rewrite it.
pub async fn ensure_invoice(order: &Order) -> laravel::Result<Invoice> {
    if let Some(invoice) = invoice_for_order(order.id).await? {
        return Ok(invoice);
    }
    let paid = order.payment_status == "paid" || order.paid_at.is_some();
    let invoice = create!(Invoice {
        order_id: order.id,
        number: next_number("invoice", "INV").await?,
        status: if paid { "paid".to_string() } else { "unpaid".to_string() },
        currency: order.currency.clone(),
        subtotal_cents: order.subtotal_cents,
        discount_cents: order.discount_cents,
        shipping_cents: order.shipping_cents,
        tax_cents: order.tax_cents,
        tax_inclusive: order.tax_inclusive,
        total_cents: order.total_cents,
        paid_cents: if paid { order.total_cents } else { 0 },
        refunded_cents: 0_i64,
        issued_at: Some(laravel::now().timestamp()),
        paid_at: order.paid_at,
        emailed_at: None::<Timestamp>,
    })
    .await?;
    for item in order_items(order.id).await? {
        let _ = create!(InvoiceItem {
            invoice_id: invoice.id,
            order_item_id: Some(item.id),
            name: match &item.variant_name {
                Some(variant) => format!("{} — {}", item.product_name, variant),
                None => item.product_name.clone(),
            },
            sku: item.sku.clone(),
            quantity: item.quantity,
            unit_price_cents: item.unit_price_cents,
            line_total_cents: item.line_total_cents,
            tax_cents: item.tax_cents,
        })
        .await?;
    }
    record_history(
        order.id,
        None,
        "system",
        Some(order.status.clone()),
        Some(order.payment_status.clone()),
        Some(format!("Invoice {} issued.", invoice.number)),
        true,
    )
    .await?;
    Ok(invoice)
}

pub async fn email_invoice(order: &Order, invoice: &Invoice) -> laravel::Result<()> {
    crate::mail::send_invoice_email(order, invoice).await?;
    let mut invoice = invoice.clone();
    update!(invoice {
        emailed_at: laravel::now()
    })
    .await?;
    Ok(())
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn money(cents: i64, currency: &str) -> String {
    format!("{currency} {}.{:02}", cents / 100, (cents % 100).abs())
}

/// Printable invoice HTML; also the source document for the PDF.
pub async fn invoice_html(order: &Order, invoice: &Invoice) -> laravel::Result<String> {
    let items = InvoiceItem::query()
        .filter(InvoiceItem::invoice_id.eq(invoice.id))
        .order_by(InvoiceItem::id.asc())
        .get()
        .await?;
    let mut rows = String::new();
    for item in &items {
        rows.push_str(&format!(
            "<tr><td>{}{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
            escape_html(&item.name),
            item.sku
                .as_ref()
                .map(|sku| format!("<br><small>{}</small>", escape_html(sku)))
                .unwrap_or_default(),
            item.quantity,
            money(item.unit_price_cents, &invoice.currency),
            money(item.tax_cents, &invoice.currency),
            money(item.line_total_cents, &invoice.currency),
        ));
    }
    Ok(format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>Invoice {}</title>\
         <style>body{{font-family:sans-serif;color:#222;margin:40px}}table{{width:100%;border-collapse:collapse}}\
         th,td{{border-bottom:1px solid #ddd;padding:8px;text-align:left}}td:nth-child(n+2),th:nth-child(n+2){{text-align:right}}\
         .totals{{margin-left:auto;width:280px}}.totals div{{display:flex;justify-content:space-between;padding:4px 0}}</style></head><body>\
         <h1>Invoice {}</h1><p>Order {} &middot; {}</p>\
         <p>{} &lt;{}&gt;</p>{}\
         <table><thead><tr><th>Item</th><th>Qty</th><th>Unit</th><th>Tax</th><th>Total</th></tr></thead><tbody>{}</tbody></table>\
         <div class=\"totals\"><div><span>Subtotal</span><span>{}</span></div>\
         <div><span>Discount</span><span>-{}</span></div>\
         <div><span>Shipping</span><span>{}</span></div>\
         <div><span>Tax{}</span><span>{}</span></div>\
         <div><strong>Total</strong><strong>{}</strong></div>\
         <div><span>Paid</span><span>{}</span></div>\
         <div><span>Refunded</span><span>{}</span></div></div>\
         </body></html>",
        escape_html(&invoice.number),
        escape_html(&invoice.number),
        escape_html(&order.number),
        escape_html(&invoice.status),
        escape_html(&order.customer_name),
        escape_html(&order.customer_email),
        order
            .shipping_address
            .as_ref()
            .map(|address| format!("<p>{}</p>", escape_html(address).replace('\n', "<br>")))
            .unwrap_or_default(),
        rows,
        money(invoice.subtotal_cents, &invoice.currency),
        money(invoice.discount_cents, &invoice.currency),
        money(invoice.shipping_cents, &invoice.currency),
        if invoice.tax_inclusive { " (included)" } else { "" },
        money(invoice.tax_cents, &invoice.currency),
        money(invoice.total_cents, &invoice.currency),
        money(invoice.paid_cents, &invoice.currency),
        money(invoice.refunded_cents, &invoice.currency),
    ))
}

/// Render the invoice PDF through the rupirate facade (printpdf engine:
/// in-process, no Chrome binary needed at runtime).
pub async fn invoice_pdf(order: &Order, invoice: &Invoice) -> laravel::Result<Vec<u8>> {
    let html = invoice_html(order, invoice).await?;
    rupirate::pdf::Pdf::from_html(html)
        .engine(rupirate::pdf::Engine::PrintPdf)
        .paper_size("A4")
        .name(format!("{}.pdf", invoice.number))
        .bytes()
        .await
        .map_err(|error| laravel::abort_with(500, format!("invoice PDF failed: {error}")))
}

// ------------------------------------------------------------- transactions

pub struct NewTransaction {
    pub invoice_id: Option<i64>,
    pub refund_id: Option<i64>,
    pub kind: &'static str,
    pub gateway: Option<String>,
    pub gateway_id: Option<String>,
    pub amount_cents: i64,
    pub status: &'static str,
    pub note: Option<String>,
}

pub async fn record_transaction(order: &Order, input: NewTransaction) -> laravel::Result<PaymentTransaction> {
    create!(PaymentTransaction {
        order_id: order.id,
        invoice_id: input.invoice_id,
        refund_id: input.refund_id,
        kind: input.kind.to_string(),
        method_code: order.payment_method_code.clone(),
        method_title: order.payment_method_title.clone(),
        gateway: input.gateway,
        gateway_id: input.gateway_id,
        amount_cents: input.amount_cents,
        currency: order.currency.clone(),
        status: input.status.to_string(),
        note: input.note,
    })
    .await
}

/// Record a captured payment: invoice + ledger row + history + invoice
/// email. Idempotent — webhook retries and admin re-saves find the
/// existing payment/capture row and do nothing twice.
pub async fn record_payment(order: &Order, gateway_id: Option<&str>) -> laravel::Result<Invoice> {
    let invoice = ensure_invoice(order).await?;
    let existing = PaymentTransaction::query()
        .filter(PaymentTransaction::order_id.eq(order.id))
        .get()
        .await?
        .into_iter()
        .any(|row| row.kind == "payment" || row.kind == "capture");
    if existing {
        return Ok(invoice);
    }

    let is_stripe = order.payment_method_code.as_deref() == Some("stripe")
        || order.stripe_payment_intent_id.is_some()
        || order.stripe_checkout_session_id.is_some();
    let gateway_id = gateway_id
        .map(str::to_string)
        .or_else(|| order.stripe_payment_intent_id.clone())
        .or_else(|| order.stripe_checkout_session_id.clone());
    record_transaction(
        order,
        NewTransaction {
            invoice_id: Some(invoice.id),
            refund_id: None,
            kind: if is_stripe { "capture" } else { "payment" },
            gateway: is_stripe.then(|| "stripe".to_string()),
            gateway_id,
            amount_cents: order.total_cents,
            status: "succeeded",
            note: None,
        },
    )
    .await?;

    let mut invoice = invoice;
    if invoice.status == "unpaid" {
        update!(invoice {
            status: "paid".to_string(),
            paid_cents: order.total_cents,
            paid_at: order.paid_at.or(Some(laravel::now().timestamp())),
        })
        .await?;
    }
    record_history(
        order.id,
        None,
        "status",
        Some(order.status.clone()),
        Some("paid".to_string()),
        Some(format!("Payment received for order {}.", order.number)),
        true,
    )
    .await?;
    if invoice.emailed_at.is_none() {
        // Best-effort: a mail failure must not fail the payment webhook.
        if let Err(error) = email_invoice(order, &invoice).await {
            tracing::error!(order_id = order.id, %error, "Failed to email invoice");
        }
    }
    Ok(invoice)
}

// --------------------------------------------------------------- shipments

pub async fn shipped_quantities(order_id: i64) -> laravel::Result<Vec<(i64, i64, i64)>> {
    // (order_item_id, shipped, delivered) across non-cancelled shipments.
    let shipments = Shipment::query().filter(Shipment::order_id.eq(order_id)).get().await?;
    let mut totals: Vec<(i64, i64, i64)> = Vec::new();
    for shipment in shipments {
        if shipment.status == "cancelled" || shipment.status == "pending" {
            continue;
        }
        let items = ShipmentItem::query()
            .filter(ShipmentItem::shipment_id.eq(shipment.id))
            .get()
            .await?;
        for item in items {
            match totals.iter_mut().find(|row| row.0 == item.order_item_id) {
                Some(row) => {
                    row.1 += item.quantity;
                    if shipment.status == "delivered" {
                        row.2 += item.quantity;
                    }
                }
                None => totals.push((
                    item.order_item_id,
                    item.quantity,
                    if shipment.status == "delivered" {
                        item.quantity
                    } else {
                        0
                    },
                )),
            }
        }
    }
    Ok(totals)
}

async fn shippable_items(order_id: i64) -> laravel::Result<Vec<OrderItem>> {
    let mut rows = Vec::new();
    for item in order_items(order_id).await? {
        let needs = match item.product_id {
            Some(product_id) => Product::find(product_id)
                .await?
                .map(|product| product.needs_shipping())
                .unwrap_or(true),
            None => true,
        };
        if needs {
            rows.push(item);
        }
    }
    Ok(rows)
}

/// Derive order status from shipment quantities:
/// processing → partially_shipped → shipped → completed.
pub async fn refresh_order_status(order_id: i64) -> laravel::Result<Option<String>> {
    let Some(mut order) = Order::find(order_id).await? else {
        return Ok(None);
    };
    if order.status == "cancelled" {
        return Ok(Some(order.status));
    }
    let items = shippable_items(order_id).await?;
    if items.is_empty() {
        return Ok(Some(order.status));
    }
    let totals = shipped_quantities(order_id).await?;
    let ordered: i64 = items.iter().map(|item| item.quantity).sum();
    let shipped: i64 = totals.iter().map(|row| row.1).sum();
    let delivered: i64 = totals.iter().map(|row| row.2).sum();
    let next = if delivered >= ordered {
        "completed"
    } else if shipped >= ordered {
        "shipped"
    } else if shipped > 0 {
        "partially_shipped"
    } else if order.status == "pending" {
        "pending"
    } else {
        "processing"
    };
    if order.status != next {
        let status = next.to_string();
        update!(order { status: status.clone() }).await?;
        record_history(
            order_id,
            None,
            "status",
            Some(status.clone()),
            Some(order.payment_status.clone()),
            Some(format!("Order status changed to {}.", status.replace('_', " "))),
            true,
        )
        .await?;
    }
    Ok(Some(next.to_string()))
}

pub struct NewShipment {
    pub seller_id: Option<i64>,
    pub carrier: Option<String>,
    pub tracking_number: Option<String>,
    pub notes: Option<String>,
    pub mark_shipped: bool,
    pub items: Vec<ItemQuantity>,
}

/// Create a (partial) shipment. Returns Err(message) for validation
/// failures the admin form should show.
pub async fn create_shipment(order: &Order, user_id: Option<i64>, input: NewShipment) -> Result<Shipment, String> {
    if order.status == "cancelled" {
        return Err("A cancelled order cannot be shipped.".to_string());
    }
    let items = order_items(order.id).await.map_err(|e| e.to_string())?;
    let totals = shipped_quantities(order.id).await.map_err(|e| e.to_string())?;
    // Pending shipments also reserve their quantities against re-shipping.
    let pending = Shipment::query()
        .filter(Shipment::order_id.eq(order.id) & Shipment::status.eq("pending".to_string()))
        .get()
        .await
        .map_err(|e| e.to_string())?;
    let mut allocated: Vec<(i64, i64)> = totals.iter().map(|row| (row.0, row.1)).collect();
    for shipment in &pending {
        for row in ShipmentItem::query()
            .filter(ShipmentItem::shipment_id.eq(shipment.id))
            .get()
            .await
            .map_err(|e| e.to_string())?
        {
            match allocated.iter_mut().find(|entry| entry.0 == row.order_item_id) {
                Some(entry) => entry.1 += row.quantity,
                None => allocated.push((row.order_item_id, row.quantity)),
            }
        }
    }

    let mut lines: Vec<(OrderItem, i64)> = Vec::new();
    for requested in &input.items {
        if requested.quantity <= 0 {
            continue;
        }
        let Some(item) = items.iter().find(|item| item.id == requested.order_item_id) else {
            return Err("A shipment line does not belong to this order.".to_string());
        };
        let already = allocated
            .iter()
            .find(|entry| entry.0 == item.id)
            .map(|entry| entry.1)
            .unwrap_or(0);
        if already + requested.quantity > item.quantity {
            return Err(format!(
                "Only {} of \"{}\" remain to ship.",
                item.quantity - already,
                item.product_name
            ));
        }
        lines.push((item.clone(), requested.quantity));
    }
    if lines.is_empty() {
        return Err("Choose at least one item quantity to ship.".to_string());
    }

    let shipment = create!(Shipment {
        order_id: order.id,
        number: next_number("shipment", "SHP").await.map_err(|e| e.to_string())?,
        status: if input.mark_shipped {
            "shipped".to_string()
        } else {
            "pending".to_string()
        },
        carrier: clean(input.carrier),
        tracking_number: clean(input.tracking_number),
        shipped_at: input.mark_shipped.then(|| laravel::now().timestamp()),
        delivered_at: None::<Timestamp>,
        notes: clean(input.notes),
        seller_id: input.seller_id,
    })
    .await
    .map_err(|e| e.to_string())?;
    for (item, quantity) in &lines {
        let _ = create!(ShipmentItem {
            shipment_id: shipment.id,
            order_item_id: item.id,
            quantity: *quantity,
        })
        .await
        .map_err(|e| e.to_string())?;
    }

    if input.mark_shipped {
        deduct_shipment(order, &shipment, &lines)
            .await
            .map_err(|e| e.to_string())?;
        email_shipment(order, &shipment).await;
    }
    record_history(
        order.id,
        user_id,
        "system",
        None,
        None,
        Some(format!(
            "Shipment {} {}.",
            shipment.number,
            if input.mark_shipped { "shipped" } else { "created" }
        )),
        true,
    )
    .await
    .map_err(|e| e.to_string())?;
    activity(user_id, order.id, "Created shipment", "shipment_created").await;
    refresh_order_status(order.id).await.map_err(|e| e.to_string())?;
    if input.mark_shipped {
        crate::webhooks::dispatch_order_event_extra(
            "order.shipped",
            order,
            "shipment",
            serde_json::json!({
                "id": shipment.id,
                "number": shipment.number,
                "status": shipment.status,
                "carrier": shipment.carrier,
                "tracking_number": shipment.tracking_number,
            }),
        )
        .await;
    }
    Ok(shipment)
}

async fn deduct_shipment(order: &Order, shipment: &Shipment, lines: &[(OrderItem, i64)]) -> laravel::Result<()> {
    let totals = shipped_quantities(order.id).await?;
    for (item, quantity) in lines {
        let shipped_after = totals.iter().find(|row| row.0 == item.id).map(|row| row.1).unwrap_or(0);
        inventory::deduct_order_item_shipment(
            order.id,
            item.id,
            shipped_after - quantity,
            shipped_after,
            item.quantity,
        )
        .await?;
    }
    let _ = shipment;
    Ok(())
}

async fn email_shipment(order: &Order, shipment: &Shipment) {
    let tracking = match (&shipment.carrier, &shipment.tracking_number) {
        (Some(carrier), Some(number)) => format!("{carrier} tracking: {number}"),
        (None, Some(number)) => format!("Tracking: {number}"),
        _ => String::new(),
    };
    if let Err(error) = crate::mail::send_sales_update(
        &order.customer_email,
        &order.customer_name,
        &format!("Order {} has shipped", order.number),
        "Your order has shipped",
        &format!("Shipment {} for order {} is on its way.", shipment.number, order.number),
        &tracking,
        order.id,
    )
    .await
    {
        tracing::error!(order_id = order.id, %error, "Failed to email shipment");
    }
}

/// pending → shipped (deduct + email), shipped → delivered,
/// pending → cancelled. Anything else is rejected.
pub async fn update_shipment_status(
    order: &Order,
    shipment: &Shipment,
    user_id: Option<i64>,
    next: &str,
    carrier: Option<String>,
    tracking_number: Option<String>,
) -> Result<Shipment, String> {
    let allowed = matches!(
        (shipment.status.as_str(), next),
        ("pending", "shipped") | ("pending", "cancelled") | ("shipped", "delivered")
    );
    if !allowed {
        return Err(format!("A {} shipment cannot become {}.", shipment.status, next));
    }
    let mut shipment = shipment.clone();
    let status = next.to_string();
    let shipped_at = if next == "shipped" {
        Some(laravel::now().timestamp())
    } else {
        shipment.shipped_at
    };
    let delivered_at = if next == "delivered" {
        Some(laravel::now().timestamp())
    } else {
        shipment.delivered_at
    };
    let carrier = clean(carrier).or_else(|| shipment.carrier.clone());
    let tracking_number = clean(tracking_number).or_else(|| shipment.tracking_number.clone());
    update!(shipment {
        status: status.clone(),
        shipped_at,
        delivered_at,
        carrier,
        tracking_number,
    })
    .await
    .map_err(|e| e.to_string())?;

    if next == "shipped" {
        let rows = ShipmentItem::query()
            .filter(ShipmentItem::shipment_id.eq(shipment.id))
            .get()
            .await
            .map_err(|e| e.to_string())?;
        let items = order_items(order.id).await.map_err(|e| e.to_string())?;
        let lines: Vec<(OrderItem, i64)> = rows
            .iter()
            .filter_map(|row| {
                items
                    .iter()
                    .find(|item| item.id == row.order_item_id)
                    .map(|item| (item.clone(), row.quantity))
            })
            .collect();
        deduct_shipment(order, &shipment, &lines)
            .await
            .map_err(|e| e.to_string())?;
        email_shipment(order, &shipment).await;
    }
    record_history(
        order.id,
        user_id,
        "system",
        None,
        None,
        Some(format!("Shipment {} {}.", shipment.number, next)),
        true,
    )
    .await
    .map_err(|e| e.to_string())?;
    activity(user_id, order.id, "Updated shipment", "shipment_updated").await;
    refresh_order_status(order.id).await.map_err(|e| e.to_string())?;
    if next == "shipped" {
        crate::webhooks::dispatch_order_event_extra(
            "order.shipped",
            order,
            "shipment",
            serde_json::json!({
                "id": shipment.id,
                "number": shipment.number,
                "status": shipment.status,
                "carrier": shipment.carrier,
                "tracking_number": shipment.tracking_number,
            }),
        )
        .await;
    }
    Ok(shipment)
}

// ----------------------------------------------------------------- refunds

pub struct NewRefund {
    pub items: Vec<ItemQuantity>,
    pub shipping_cents: i64,
    pub tax_cents: i64,
    pub reason: Option<String>,
    pub restock: bool,
    pub inventory_source_id: Option<i64>,
    pub return_request_id: Option<i64>,
}

pub async fn refunded_quantities(order_id: i64) -> laravel::Result<Vec<(i64, i64)>> {
    let refunds = Refund::query().filter(Refund::order_id.eq(order_id)).get().await?;
    let mut totals: Vec<(i64, i64)> = Vec::new();
    for refund in refunds {
        for row in RefundItem::query()
            .filter(RefundItem::refund_id.eq(refund.id))
            .get()
            .await?
        {
            match totals.iter_mut().find(|entry| entry.0 == row.order_item_id) {
                Some(entry) => entry.1 += row.quantity,
                None => totals.push((row.order_item_id, row.quantity)),
            }
        }
    }
    Ok(totals)
}

async fn restock_item(
    order: &Order,
    item: &OrderItem,
    quantity: i64,
    source_id: i64,
    reason: &str,
) -> laravel::Result<()> {
    let Some(product_id) = item.product_id else {
        return Ok(());
    };
    let Some(product) = Product::find(product_id).await? else {
        return Ok(());
    };
    if let Some(variant_id) = item.variant_id {
        return inventory::restock(
            source_id,
            Pool::variant(product_id, variant_id),
            quantity,
            Some(order.id),
            reason,
        )
        .await;
    }
    match product.product_type.as_str() {
        "virtual" | "downloadable" => Ok(()),
        "bundle" => {
            let components = ProductComponent::query()
                .filter(ProductComponent::product_id.eq(product_id) & ProductComponent::kind.eq("bundle".to_string()))
                .get()
                .await?;
            if components.is_empty() {
                return inventory::restock(source_id, Pool::product(product_id), quantity, Some(order.id), reason)
                    .await;
            }
            for component in components {
                inventory::restock(
                    source_id,
                    Pool::product(component.component_product_id),
                    component.quantity * quantity,
                    Some(order.id),
                    reason,
                )
                .await?;
            }
            Ok(())
        }
        _ => inventory::restock(source_id, Pool::product(product_id), quantity, Some(order.id), reason).await,
    }
}

/// Create a partial/full refund. Money reconciles against prior refunds;
/// stock restocks only units that actually left (shipped or paid).
pub async fn create_refund(order: &Order, user_id: Option<i64>, input: NewRefund) -> Result<Refund, String> {
    if !matches!(order.payment_status.as_str(), "paid" | "partially_refunded") {
        return Err("Only a paid order can be refunded.".to_string());
    }
    let items = order_items(order.id).await.map_err(|e| e.to_string())?;
    let refunded = refunded_quantities(order.id).await.map_err(|e| e.to_string())?;
    let prior = Refund::query()
        .filter(Refund::order_id.eq(order.id))
        .get()
        .await
        .map_err(|e| e.to_string())?;
    let prior_shipping: i64 = prior.iter().map(|row| row.shipping_cents).sum();
    let prior_tax: i64 = prior.iter().map(|row| row.tax_cents).sum();
    let prior_total: i64 = prior.iter().map(|row| row.amount_cents).sum();
    if input.shipping_cents < 0 || prior_shipping + input.shipping_cents > order.shipping_cents {
        return Err("Shipping refund exceeds the shipping charged.".to_string());
    }
    if input.tax_cents < 0 || prior_tax + input.tax_cents > order.tax_cents {
        return Err("Tax refund exceeds the tax charged.".to_string());
    }

    let mut lines: Vec<(OrderItem, i64, i64)> = Vec::new();
    let mut items_total = 0_i64;
    for requested in &input.items {
        if requested.quantity <= 0 {
            continue;
        }
        let Some(item) = items.iter().find(|item| item.id == requested.order_item_id) else {
            return Err("A refund line does not belong to this order.".to_string());
        };
        let already = refunded
            .iter()
            .find(|entry| entry.0 == item.id)
            .map(|entry| entry.1)
            .unwrap_or(0);
        if already + requested.quantity > item.quantity {
            return Err(format!(
                "Only {} of \"{}\" remain refundable.",
                item.quantity - already,
                item.product_name
            ));
        }
        let amount = item.unit_price_cents * requested.quantity;
        items_total += amount;
        lines.push((item.clone(), requested.quantity, amount));
    }
    if lines.is_empty() && input.shipping_cents == 0 && input.tax_cents == 0 {
        return Err("Choose refund items or a shipping/tax adjustment.".to_string());
    }
    let mut amount_cents = items_total + input.shipping_cents + input.tax_cents;
    // A full refund (every remaining unit plus all remaining shipping
    // and tax) returns exactly what was paid, so coupon discount is
    // not refunded twice.
    let all_items = items.iter().all(|item| {
        let already = refunded
            .iter()
            .find(|entry| entry.0 == item.id)
            .map(|entry| entry.1)
            .unwrap_or(0);
        let now = lines
            .iter()
            .find(|(line, _, _)| line.id == item.id)
            .map(|(_, quantity, _)| *quantity)
            .unwrap_or(0);
        already + now >= item.quantity
    });
    if all_items
        && prior_shipping + input.shipping_cents >= order.shipping_cents
        && prior_tax + input.tax_cents >= order.tax_cents
    {
        amount_cents = order.total_cents - prior_total;
    }
    if amount_cents <= 0 || prior_total + amount_cents > order.total_cents {
        return Err("Refund exceeds the order total.".to_string());
    }

    let source_id = if input.restock {
        match input.inventory_source_id {
            Some(id) => {
                if InventorySource::find(id).await.map_err(|e| e.to_string())?.is_none() {
                    return Err("Choose an existing inventory source for restocking.".to_string());
                }
                Some(id)
            }
            None => Some(inventory::ensure_default_source().await.map_err(|e| e.to_string())?.id),
        }
    } else {
        None
    };

    let invoice = invoice_for_order(order.id).await.map_err(|e| e.to_string())?;
    let is_stripe = order.payment_method_code.as_deref() == Some("stripe") || order.stripe_payment_intent_id.is_some();
    // Cashier has no refund API yet: card refunds are recorded for
    // manual completion in the gateway dashboard.
    let (status, gateway, gateway_status) = if is_stripe {
        (
            "manual_required",
            Some("stripe".to_string()),
            Some("manual_required: cashier has no refund API".to_string()),
        )
    } else {
        ("recorded", None, Some("recorded".to_string()))
    };
    let refund = create!(Refund {
        order_id: order.id,
        invoice_id: invoice.as_ref().map(|row| row.id),
        return_request_id: input.return_request_id,
        number: next_number("refund", "REF").await.map_err(|e| e.to_string())?,
        status: status.to_string(),
        amount_cents,
        shipping_cents: input.shipping_cents,
        tax_cents: input.tax_cents,
        currency: order.currency.clone(),
        reason: clean(input.reason),
        method_code: order.payment_method_code.clone(),
        method_title: order.payment_method_title.clone(),
        gateway: gateway.clone(),
        gateway_id: order.stripe_payment_intent_id.clone(),
        gateway_status,
        restocked: input.restock,
        inventory_source_id: source_id,
    })
    .await
    .map_err(|e| e.to_string())?;
    for (item, quantity, amount) in &lines {
        let _ = create!(RefundItem {
            refund_id: refund.id,
            order_item_id: item.id,
            quantity: *quantity,
            amount_cents: *amount,
            tax_cents: if item.quantity > 0 {
                item.tax_cents * quantity / item.quantity
            } else {
                0
            },
        })
        .await
        .map_err(|e| e.to_string())?;
        if let Some(source_id) = source_id {
            restock_item(order, item, *quantity, source_id, "refund restock")
                .await
                .map_err(|e| e.to_string())?;
        }
    }

    record_transaction(
        order,
        NewTransaction {
            invoice_id: invoice.as_ref().map(|row| row.id),
            refund_id: Some(refund.id),
            kind: "refund",
            gateway,
            gateway_id: order.stripe_payment_intent_id.clone(),
            amount_cents,
            status,
            note: refund.reason.clone(),
        },
    )
    .await
    .map_err(|e| e.to_string())?;

    let fully = prior_total + amount_cents >= order.total_cents;
    let payment_status = if fully { "refunded" } else { "partially_refunded" };
    Order::query()
        .filter(Order::id.eq(order.id))
        .update()
        .payment_status(payment_status.to_string())
        .await
        .map_err(|e| e.to_string())?;
    if let Some(mut invoice) = invoice {
        update!(invoice {
            status: payment_status.to_string(),
            refunded_cents: prior_total + amount_cents,
        })
        .await
        .map_err(|e| e.to_string())?;
    }
    // Phase 6b: loyalty earn reverses / redeem restores with refunds.
    let _ = crate::b2b::on_refund(order, refund.id, amount_cents, fully).await;
    // Phase 6c: seller earnings reverse proportionally with refunds.
    let _ = crate::marketplace::on_refund(order, refund.id).await;
    record_history(
        order.id,
        user_id,
        "status",
        Some(order.status.clone()),
        Some(payment_status.to_string()),
        Some(format!(
            "Refund {} of {} issued.",
            refund.number,
            money(amount_cents, &order.currency)
        )),
        true,
    )
    .await
    .map_err(|e| e.to_string())?;
    activity(user_id, order.id, "Created refund", "refund_created").await;
    if let Err(error) = crate::mail::send_sales_update(
        &order.customer_email,
        &order.customer_name,
        &format!("Refund for order {}", order.number),
        "Your refund is on its way",
        &format!(
            "Refund {} of {} has been issued for order {}.",
            refund.number,
            money(amount_cents, &order.currency),
            order.number
        ),
        refund.reason.as_deref().unwrap_or(""),
        order.id,
    )
    .await
    {
        tracing::error!(order_id = order.id, %error, "Failed to email refund");
    }
    crate::webhooks::dispatch_order_event_extra(
        "order.refunded",
        order,
        "refund",
        serde_json::json!({
            "id": refund.id,
            "number": refund.number,
            "status": refund.status,
            "amount_cents": refund.amount_cents,
            "shipping_cents": refund.shipping_cents,
            "tax_cents": refund.tax_cents,
            "currency": refund.currency,
            "reason": refund.reason,
        }),
    )
    .await;
    Ok(refund)
}

// --------------------------------------------------------------------- RMA

pub async fn create_return(
    order: &Order,
    user_id: Option<i64>,
    reason: &str,
    requested: Vec<ItemQuantity>,
) -> Result<ReturnRequest, String> {
    let items = order_items(order.id).await.map_err(|e| e.to_string())?;
    let shipped = shipped_quantities(order.id).await.map_err(|e| e.to_string())?;
    let existing = ReturnRequest::query()
        .filter(ReturnRequest::order_id.eq(order.id))
        .get()
        .await
        .map_err(|e| e.to_string())?;
    let mut returned: Vec<(i64, i64)> = Vec::new();
    for request in existing
        .iter()
        .filter(|row| row.status != "rejected" && row.status != "closed")
    {
        for row in ReturnItem::query()
            .filter(ReturnItem::return_request_id.eq(request.id))
            .get()
            .await
            .map_err(|e| e.to_string())?
        {
            match returned.iter_mut().find(|entry| entry.0 == row.order_item_id) {
                Some(entry) => entry.1 += row.quantity,
                None => returned.push((row.order_item_id, row.quantity)),
            }
        }
    }
    let mut lines: Vec<(OrderItem, i64)> = Vec::new();
    for line in &requested {
        if line.quantity <= 0 {
            continue;
        }
        let Some(item) = items.iter().find(|item| item.id == line.order_item_id) else {
            return Err("A return line does not belong to this order.".to_string());
        };
        let shipped_qty = shipped
            .iter()
            .find(|row| row.0 == item.id)
            .map(|row| row.1)
            .unwrap_or(0);
        let already = returned
            .iter()
            .find(|entry| entry.0 == item.id)
            .map(|entry| entry.1)
            .unwrap_or(0);
        if already + line.quantity > shipped_qty {
            return Err(format!(
                "Only {} shipped unit(s) of \"{}\" can be returned.",
                shipped_qty - already,
                item.product_name
            ));
        }
        lines.push((item.clone(), line.quantity));
    }
    if lines.is_empty() {
        return Err("Choose at least one shipped item to return.".to_string());
    }
    let request = create!(ReturnRequest {
        order_id: order.id,
        user_id,
        number: next_number("return", "RMA").await.map_err(|e| e.to_string())?,
        status: "requested".to_string(),
        reason: reason.trim().to_string(),
        admin_note: None::<String>,
        refund_id: None::<i64>,
        inventory_source_id: None::<i64>,
        restocked: false,
    })
    .await
    .map_err(|e| e.to_string())?;
    for (item, quantity) in &lines {
        let _ = create!(ReturnItem {
            return_request_id: request.id,
            order_item_id: item.id,
            quantity: *quantity,
            reason: Some(reason.trim().to_string()),
        })
        .await
        .map_err(|e| e.to_string())?;
    }
    record_history(
        order.id,
        user_id,
        "system",
        None,
        None,
        Some(format!("Return {} requested.", request.number)),
        true,
    )
    .await
    .map_err(|e| e.to_string())?;
    Ok(request)
}

pub struct ReturnUpdate {
    pub status: String,
    pub admin_note: Option<String>,
    pub restock: bool,
    pub inventory_source_id: Option<i64>,
    pub refund_shipping_cents: i64,
    pub refund_tax_cents: i64,
}

/// requested → approved/rejected → received (restock) → refunded
/// (refund + restock if not already) → closed.
pub async fn update_return(
    order: &Order,
    request: &ReturnRequest,
    user_id: Option<i64>,
    input: ReturnUpdate,
) -> Result<ReturnRequest, String> {
    let allowed = matches!(
        (request.status.as_str(), input.status.as_str()),
        ("requested", "approved")
            | ("requested", "rejected")
            | ("approved", "received")
            | ("approved", "rejected")
            | ("received", "refunded")
            | ("received", "closed")
            | ("refunded", "closed")
            | ("rejected", "closed")
    );
    if !allowed {
        return Err(format!("A {} return cannot become {}.", request.status, input.status));
    }
    let mut request = request.clone();
    let mut refund_id = request.refund_id;
    let mut inventory_source_id = request.inventory_source_id;
    let mut restocked = request.restocked;
    let source_id = match input.inventory_source_id {
        Some(id) => Some(id),
        None => request.inventory_source_id,
    };

    if input.status == "received" && input.restock && !request.restocked {
        let source = match source_id {
            Some(id) => id,
            None => inventory::ensure_default_source().await.map_err(|e| e.to_string())?.id,
        };
        restock_return(order, &request, source).await?;
        restocked = true;
        inventory_source_id = Some(source);
    }

    if input.status == "refunded" {
        let rows = ReturnItem::query()
            .filter(ReturnItem::return_request_id.eq(request.id))
            .get()
            .await
            .map_err(|e| e.to_string())?;
        let refund = create_refund(
            order,
            user_id,
            NewRefund {
                items: rows
                    .iter()
                    .map(|row| ItemQuantity {
                        order_item_id: row.order_item_id,
                        quantity: row.quantity,
                    })
                    .collect(),
                shipping_cents: input.refund_shipping_cents,
                tax_cents: input.refund_tax_cents,
                reason: Some(format!("Return {}", request.number)),
                restock: input.restock && !restocked,
                inventory_source_id: source_id,
                return_request_id: Some(request.id),
            },
        )
        .await?;
        refund_id = Some(refund.id);
        if input.restock {
            restocked = true;
            inventory_source_id = refund.inventory_source_id;
        }
    }

    let status = input.status.clone();
    let admin_note = clean(input.admin_note).or_else(|| request.admin_note.clone());
    update!(request {
        status: status.clone(),
        admin_note,
        refund_id,
        inventory_source_id,
        restocked,
    })
    .await
    .map_err(|e| e.to_string())?;

    record_history(
        order.id,
        user_id,
        "system",
        None,
        None,
        Some(format!("Return {} {}.", request.number, status)),
        true,
    )
    .await
    .map_err(|e| e.to_string())?;
    activity(user_id, order.id, "Updated return", "return_updated").await;
    if let Err(error) = crate::mail::send_sales_update(
        &order.customer_email,
        &order.customer_name,
        &format!("Return {} update", request.number),
        "Return update",
        &format!("Your return {} is now {}.", request.number, status),
        request.admin_note.as_deref().unwrap_or(""),
        order.id,
    )
    .await
    {
        tracing::error!(order_id = order.id, %error, "Failed to email return update");
    }
    Ok(request)
}

async fn restock_return(order: &Order, request: &ReturnRequest, source_id: i64) -> Result<(), String> {
    let items = order_items(order.id).await.map_err(|e| e.to_string())?;
    for row in ReturnItem::query()
        .filter(ReturnItem::return_request_id.eq(request.id))
        .get()
        .await
        .map_err(|e| e.to_string())?
    {
        if let Some(item) = items.iter().find(|item| item.id == row.order_item_id) {
            restock_item(order, item, row.quantity, source_id, "return restock")
                .await
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

// ------------------------------------------------------------ shared props

/// Everything the admin/account order workspace shows, as JSON props.
pub async fn workspace_props(order_id: i64, customer_view: bool) -> serde_json::Value {
    let invoices = Invoice::query()
        .filter(Invoice::order_id.eq(order_id))
        .order_by(Invoice::id.asc())
        .get()
        .await
        .unwrap_or_default();
    let invoice_items = match invoices.first() {
        Some(invoice) => InvoiceItem::query()
            .filter(InvoiceItem::invoice_id.eq(invoice.id))
            .get()
            .await
            .unwrap_or_default(),
        None => Vec::new(),
    };
    let shipments = Shipment::query()
        .filter(Shipment::order_id.eq(order_id))
        .order_by(Shipment::id.asc())
        .get()
        .await
        .unwrap_or_default();
    let mut shipment_items = Vec::new();
    for shipment in &shipments {
        shipment_items.extend(
            ShipmentItem::query()
                .filter(ShipmentItem::shipment_id.eq(shipment.id))
                .get()
                .await
                .unwrap_or_default(),
        );
    }
    let refunds = Refund::query()
        .filter(Refund::order_id.eq(order_id))
        .order_by(Refund::id.asc())
        .get()
        .await
        .unwrap_or_default();
    let transactions = PaymentTransaction::query()
        .filter(PaymentTransaction::order_id.eq(order_id))
        .order_by(PaymentTransaction::id.asc())
        .get()
        .await
        .unwrap_or_default();
    let mut history_query = OrderHistory::query()
        .filter(OrderHistory::order_id.eq(order_id))
        .order_by(OrderHistory::id.asc());
    if customer_view {
        history_query = history_query.filter(OrderHistory::customer_visible.eq(true));
    }
    let history = history_query.get().await.unwrap_or_default();
    let returns = ReturnRequest::query()
        .filter(ReturnRequest::order_id.eq(order_id))
        .order_by(ReturnRequest::id.asc())
        .get()
        .await
        .unwrap_or_default();
    let mut return_items = Vec::new();
    for request in &returns {
        return_items.extend(
            ReturnItem::query()
                .filter(ReturnItem::return_request_id.eq(request.id))
                .get()
                .await
                .unwrap_or_default(),
        );
    }
    let sources = inventory::active_sources().await;
    serde_json::json!({
        "invoices": invoices,
        "invoiceItems": invoice_items,
        "shipments": shipments,
        "shipmentItems": shipment_items,
        "refunds": refunds,
        "transactions": transactions,
        "history": history,
        "returns": returns,
        "returnItems": return_items,
        "inventorySources": sources,
    })
}
