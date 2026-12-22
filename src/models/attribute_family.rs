use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use crate::models::AttributeFamilyAttribute;

#[model]
pub struct AttributeFamily {
    pub id: i64,
    pub name: String,
    pub code: String,
    #[default]
    pub position: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub attributes: HasMany<AttributeFamilyAttribute>,
}
