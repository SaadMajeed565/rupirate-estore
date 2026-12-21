use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct ProductAttribute {
    pub id: i64,
    pub product_id: i64,
    pub name: String,
    pub value: String,
    #[default]
    pub position: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
