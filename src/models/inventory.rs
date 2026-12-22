use laravel::model::model;
use laravel::time::Timestamp;

pub const BACKORDER_POLICIES: &[&str] = &["deny", "allow", "notify"];
pub const MOVEMENT_KINDS: &[&str] = &["reserve", "release", "deduct", "adjust", "transfer_in", "transfer_out"];
pub const RESERVATION_STATUSES: &[&str] = &["reserved", "released", "deducted", "expired"];

#[model]
pub struct InventorySource {
    pub id: i64,
    pub name: String,
    pub code: String,
    #[default]
    pub address: Option<String>,
    #[default]
    pub country: Option<String>,
    #[default]
    pub priority: i64,
    #[default]
    pub is_default: bool,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct InventorySourceChannel {
    pub id: i64,
    pub inventory_source_id: i64,
    pub channel_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct InventoryItem {
    pub id: i64,
    pub inventory_source_id: i64,
    pub product_id: i64,
    #[default]
    pub variant_id: Option<i64>,
    #[default]
    pub quantity: i64,
    #[default]
    pub reserved: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl InventoryItem {
    pub fn available(&self) -> i64 {
        self.quantity - self.reserved
    }
}

#[model]
pub struct InventoryReservation {
    pub id: i64,
    pub order_id: i64,
    #[default]
    pub order_item_id: Option<i64>,
    pub inventory_item_id: i64,
    pub product_id: i64,
    #[default]
    pub variant_id: Option<i64>,
    pub quantity: i64,
    #[default]
    pub status: String,
    #[default]
    pub expires_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct StockMovement {
    pub id: i64,
    #[default]
    pub inventory_item_id: Option<i64>,
    #[default]
    pub inventory_source_id: Option<i64>,
    #[default]
    pub product_id: Option<i64>,
    #[default]
    pub variant_id: Option<i64>,
    #[default]
    pub order_id: Option<i64>,
    pub kind: String,
    pub quantity: i64,
    #[default]
    pub reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Once-per-crossing low-stock alert state for one stock pool.
/// `variant_id` 0 means the product pool itself.
#[model]
pub struct LowStockAlertState {
    pub id: i64,
    pub product_id: i64,
    #[default]
    pub variant_id: i64,
    #[default]
    pub alerted: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
