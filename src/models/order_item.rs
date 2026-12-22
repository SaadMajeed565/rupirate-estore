use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Order, Product};

#[model]
pub struct OrderItem {
    pub id: i64,
    pub order_id: i64,
    pub product_id: Option<i64>,
    pub product_name: String,
    #[default]
    pub variant_id: Option<i64>,
    #[default]
    pub variant_name: Option<String>,
    #[default]
    pub sku: Option<String>,
    pub quantity: i64,
    pub unit_price_cents: i64,
    #[default]
    pub original_unit_price_cents: Option<i64>,
    pub line_total_cents: i64,
    #[default]
    pub tax_cents: i64,
    #[default]
    pub tax_rate_basis_points: Option<i64>,
    #[default]
    pub seller_id: Option<i64>,
    #[default]
    pub seller_name: Option<String>,
    #[default]
    pub commission_basis_points: Option<i64>,
    #[default]
    pub commission_cents: i64,
    #[default]
    pub seller_earning_cents: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub order: BelongsTo<Order>,
    #[belongs_to]
    pub product: BelongsTo<Option<Product>>,
}
