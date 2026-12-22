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
    #[default]
    pub rule_discount_cents: i64,
    #[default]
    pub gift_card_cents: i64,
    #[default]
    pub gift_card_code: Option<String>,
    #[default]
    pub loyalty_points_redeemed: i64,
    #[default]
    pub loyalty_cents: i64,
    #[default]
    pub loyalty_points_earned: i64,
    #[default]
    pub company_id: Option<i64>,
    #[default]
    pub company_name: Option<String>,
    #[default]
    pub purchase_order_number: Option<String>,
    #[default]
    pub approval_status: String,
    #[default]
    pub approved_by: Option<i64>,
    #[default]
    pub approved_at: Option<Timestamp>,
    #[default]
    pub payment_terms_days: Option<i64>,
    #[default]
    pub payment_due_at: Option<Timestamp>,
    #[default]
    pub credit_reminder_sent_at: Option<Timestamp>,
    #[default]
    pub overdue_reminder_sent_at: Option<Timestamp>,
    #[default]
    pub quote_id: Option<i64>,
    #[default]
    pub tax_cents: i64,
    #[default]
    pub tax_inclusive: bool,
    #[default]
    pub display_currency: Option<String>,
    #[default]
    pub exchange_rate: Option<String>,
    #[default]
    pub display_subtotal_cents: Option<i64>,
    #[default]
    pub display_tax_cents: Option<i64>,
    #[default]
    pub display_total_cents: Option<i64>,
    #[default]
    pub channel_id: Option<i64>,
    #[default]
    pub locale_code: Option<String>,
    #[default]
    pub shipping_method_code: Option<String>,
    #[default]
    pub shipping_method_title: Option<String>,
    #[default]
    pub payment_method_code: Option<String>,
    #[default]
    pub payment_method_title: Option<String>,
    #[default]
    pub customer_group_id: Option<i64>,
    #[default]
    pub customer_group_code: Option<String>,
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
