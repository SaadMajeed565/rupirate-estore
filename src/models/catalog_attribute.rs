use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use crate::models::AttributeOption;

pub const ATTRIBUTE_KINDS: &[&str] = &[
    "text",
    "textarea",
    "select",
    "multiselect",
    "boolean",
    "price",
    "date",
    "image",
    "file",
];

#[model]
pub struct CatalogAttribute {
    pub id: i64,
    pub code: String,
    pub name: String,
    #[default]
    pub kind: String,
    #[default]
    pub is_configurable: bool,
    #[default]
    pub is_filterable: bool,
    #[default]
    pub is_required: bool,
    #[default]
    pub position: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub options: HasMany<AttributeOption>,
}
