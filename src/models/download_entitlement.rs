use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Order, Product};

#[model]
pub struct DownloadEntitlement {
    pub id: i64,
    pub order_id: i64,
    #[default]
    pub order_item_id: Option<i64>,
    #[default]
    pub user_id: Option<i64>,
    pub customer_email: String,
    #[default]
    pub product_id: Option<i64>,
    #[default]
    pub product_download_id: Option<i64>,
    pub name: String,
    pub url: String,
    pub downloads_limit: Option<i64>,
    #[default]
    pub downloads_used: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub order: BelongsTo<Order>,
    #[belongs_to]
    pub product: BelongsTo<Option<Product>>,
}

impl DownloadEntitlement {
    pub fn remaining(&self) -> Option<i64> {
        self.downloads_limit.map(|limit| (limit - self.downloads_used).max(0))
    }

    pub fn is_exhausted(&self) -> bool {
        self.remaining() == Some(0)
    }
}
