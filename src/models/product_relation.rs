use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Product;

pub const RELATION_KINDS: &[&str] = &["related", "up_sell", "cross_sell"];

#[model]
pub struct ProductRelation {
    pub id: i64,
    pub product_id: i64,
    pub related_product_id: i64,
    #[default]
    pub kind: String,
    #[default]
    pub position: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Product>,
    #[belongs_to]
    pub related_product: BelongsTo<Product>,
}
