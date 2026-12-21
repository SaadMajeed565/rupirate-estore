use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use crate::models::order_item::OrderItem;

#[model]
pub struct Order {
    pub id: i64,
    pub number: String,
    pub user_id: Option<i64>,
    pub customer_name: String,
    pub customer_email: String,
    #[default]
    pub status: String,
    #[default]
    pub payment_status: String,
    #[default]
    pub currency: String,
    pub subtotal_cents: i64,
    #[default]
    pub shipping_cents: i64,
    pub total_cents: i64,
    pub shipping_address: Option<String>,
    pub stripe_checkout_session_id: Option<String>,
    pub stripe_payment_intent_id: Option<String>,
    pub coupon_code: Option<String>,
    #[default]
    pub discount_cents: i64,
    pub paid_at: Option<Timestamp>,
    #[default]
    pub stock_released: bool,
    pub confirmation_sent_at: Option<Timestamp>,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub items: HasMany<OrderItem>,
}
