use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use crate::models::CartItem;

#[model]
pub struct Cart {
    pub id: i64,
    pub user_id: Option<i64>,
    pub session_id: Option<String>,
    #[default]
    #[serde(skip)]
    pub api_token: Option<String>,
    #[default]
    pub currency: String,
    #[default]
    pub exchange_rate: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub items: HasMany<CartItem>,
}
