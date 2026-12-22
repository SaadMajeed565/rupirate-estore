use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::CatalogAttribute;

#[model]
pub struct AttributeOption {
    pub id: i64,
    pub catalog_attribute_id: i64,
    pub label: String,
    pub value: String,
    pub swatch: Option<String>,
    #[default]
    pub position: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub catalog_attribute: BelongsTo<CatalogAttribute>,
}
