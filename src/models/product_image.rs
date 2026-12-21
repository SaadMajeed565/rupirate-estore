use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct ProductImage {
    pub id: i64,
    pub product_id: i64,
    pub url: String,
    #[default]
    pub position: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
