use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Product;

#[model]
pub struct ProductDownload {
    pub id: i64,
    pub product_id: i64,
    pub name: String,
    pub url: String,
    pub downloads_limit: Option<i64>,
    #[default]
    pub position: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Product>,
}
