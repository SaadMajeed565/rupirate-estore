use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Address {
    pub id: i64,
    pub user_id: i64,
    #[default]
    pub label: Option<String>,
    pub name: String,
    pub phone: Option<String>,
    pub line1: String,
    pub line2: Option<String>,
    pub city: String,
    pub state: Option<String>,
    pub postal_code: String,
    #[default]
    pub country: String,
    #[default]
    pub is_default_shipping: bool,
    #[default]
    pub is_default_billing: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
