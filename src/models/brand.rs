use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use crate::models::Product;

#[model]
pub struct Brand {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub products: HasMany<Product>,
}
