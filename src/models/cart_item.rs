use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Cart, Product};

#[model]
pub struct CartItem {
    pub id: i64,
    pub cart_id: i64,
    pub product_id: i64,
    #[default]
    pub variant_id: Option<i64>,
    #[default]
    pub variant_name: Option<String>,
    #[default]
    pub booking_date: Option<String>,
    #[default]
    pub booking_start_time: Option<String>,
    #[default]
    pub subscription_plan_id: Option<i64>,
    #[default]
    pub gift_card_amount_cents: Option<i64>,
    #[default]
    pub gift_recipient_email: Option<String>,
    #[default]
    pub gift_recipient_name: Option<String>,
    #[default]
    pub gift_message: Option<String>,
    #[default]
    pub gift_deliver_date: Option<String>,
    pub quantity: i64,
    pub unit_price_cents: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub cart: BelongsTo<Cart>,
    #[belongs_to]
    pub product: BelongsTo<Product>,
}
