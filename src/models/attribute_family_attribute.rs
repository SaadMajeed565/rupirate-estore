use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{AttributeFamily, CatalogAttribute};

#[model]
pub struct AttributeFamilyAttribute {
    pub id: i64,
    pub attribute_family_id: i64,
    pub catalog_attribute_id: i64,
    #[default]
    pub group_name: String,
    #[default]
    pub position: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub attribute_family: BelongsTo<AttributeFamily>,
    #[belongs_to]
    pub catalog_attribute: BelongsTo<CatalogAttribute>,
}
