use laravel::model::model;
use laravel::time::Timestamp;

pub const INVOICE_STATUSES: &[&str] = &["unpaid", "paid", "partially_refunded", "refunded", "void"];
pub const SHIPMENT_STATUSES: &[&str] = &["pending", "shipped", "delivered", "cancelled"];
pub const RETURN_STATUSES: &[&str] = &["requested", "approved", "rejected", "received", "refunded", "closed"];

#[model]
pub struct SalesSequence {
    pub id: i64,
    pub name: String,
    #[default]
    pub last_value: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct Invoice {
    pub id: i64,
    pub order_id: i64,
    pub number: String,
    #[default]
    pub status: String,
    #[default]
    pub currency: String,
    #[default]
    pub subtotal_cents: i64,
    #[default]
    pub discount_cents: i64,
    #[default]
    pub shipping_cents: i64,
    #[default]
    pub tax_cents: i64,
    #[default]
    pub tax_inclusive: bool,
    #[default]
    pub total_cents: i64,
    #[default]
    pub paid_cents: i64,
    #[default]
    pub refunded_cents: i64,
    #[default]
    pub issued_at: Option<Timestamp>,
    #[default]
    pub paid_at: Option<Timestamp>,
    #[default]
    pub emailed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct InvoiceItem {
    pub id: i64,
    pub invoice_id: i64,
    #[default]
    pub order_item_id: Option<i64>,
    pub name: String,
    #[default]
    pub sku: Option<String>,
    pub quantity: i64,
    pub unit_price_cents: i64,
    pub line_total_cents: i64,
    #[default]
    pub tax_cents: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct Shipment {
    pub id: i64,
    pub order_id: i64,
    pub number: String,
    #[default]
    pub status: String,
    #[default]
    pub carrier: Option<String>,
    #[default]
    pub tracking_number: Option<String>,
    #[default]
    pub shipped_at: Option<Timestamp>,
    #[default]
    pub delivered_at: Option<Timestamp>,
    #[default]
    pub notes: Option<String>,
    #[default]
    pub seller_id: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct ShipmentItem {
    pub id: i64,
    pub shipment_id: i64,
    pub order_item_id: i64,
    pub quantity: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct ReturnRequest {
    pub id: i64,
    pub order_id: i64,
    #[default]
    pub user_id: Option<i64>,
    pub number: String,
    #[default]
    pub status: String,
    pub reason: String,
    #[default]
    pub admin_note: Option<String>,
    #[default]
    pub refund_id: Option<i64>,
    #[default]
    pub inventory_source_id: Option<i64>,
    #[default]
    pub restocked: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct ReturnItem {
    pub id: i64,
    pub return_request_id: i64,
    pub order_item_id: i64,
    pub quantity: i64,
    #[default]
    pub reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct Refund {
    pub id: i64,
    pub order_id: i64,
    #[default]
    pub invoice_id: Option<i64>,
    #[default]
    pub return_request_id: Option<i64>,
    pub number: String,
    #[default]
    pub status: String,
    #[default]
    pub amount_cents: i64,
    #[default]
    pub shipping_cents: i64,
    #[default]
    pub tax_cents: i64,
    #[default]
    pub currency: String,
    #[default]
    pub reason: Option<String>,
    #[default]
    pub method_code: Option<String>,
    #[default]
    pub method_title: Option<String>,
    #[default]
    pub gateway: Option<String>,
    #[default]
    pub gateway_id: Option<String>,
    #[default]
    pub gateway_status: Option<String>,
    #[default]
    pub restocked: bool,
    #[default]
    pub inventory_source_id: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct RefundItem {
    pub id: i64,
    pub refund_id: i64,
    pub order_item_id: i64,
    pub quantity: i64,
    pub amount_cents: i64,
    #[default]
    pub tax_cents: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct PaymentTransaction {
    pub id: i64,
    pub order_id: i64,
    #[default]
    pub invoice_id: Option<i64>,
    #[default]
    pub refund_id: Option<i64>,
    pub kind: String,
    #[default]
    pub method_code: Option<String>,
    #[default]
    pub method_title: Option<String>,
    #[default]
    pub gateway: Option<String>,
    #[default]
    pub gateway_id: Option<String>,
    pub amount_cents: i64,
    #[default]
    pub currency: String,
    #[default]
    pub status: String,
    #[default]
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct OrderHistory {
    pub id: i64,
    pub order_id: i64,
    #[default]
    pub user_id: Option<i64>,
    #[default]
    pub kind: String,
    #[default]
    pub status: Option<String>,
    #[default]
    pub payment_status: Option<String>,
    #[default]
    pub comment: Option<String>,
    #[default]
    pub customer_visible: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
