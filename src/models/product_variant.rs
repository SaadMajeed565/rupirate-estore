use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Product;

#[model]
pub struct ProductVariant {
    pub id: i64,
    pub product_id: i64,
    pub sku: Option<String>,
    pub name: String,
    pub price_cents: i64,
    pub compare_at_price_cents: Option<i64>,
    #[default]
    pub stock: i64,
    pub image_url: Option<String>,
    pub options: Option<String>,
    #[default]
    pub is_active: bool,
    #[default]
    pub position: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Product>,
}

impl ProductVariant {
    pub fn is_available(&self) -> bool {
        self.is_active && self.stock > 0
    }
}
