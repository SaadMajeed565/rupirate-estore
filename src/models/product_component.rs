use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Product;

pub const COMPONENT_KINDS: &[&str] = &["grouped", "bundle"];

#[model]
pub struct ProductComponent {
    pub id: i64,
    pub product_id: i64,
    pub component_product_id: i64,
    #[default]
    pub kind: String,
    #[default]
    pub quantity: i64,
    #[default]
    pub is_required: bool,
    #[default]
    pub position: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Product>,
    #[belongs_to]
    pub component_product: BelongsTo<Product>,
}
