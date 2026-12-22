use laravel::model::model;
use laravel::time::Timestamp;

pub const SHIPPING_KINDS: &[&str] = &["flat", "free", "weight", "per_item", "pickup"];

#[model]
pub struct ShippingZone {
    pub id: i64,
    pub name: String,
    pub code: String,
    #[default]
    pub is_active: bool,
    #[default]
    pub position: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct ShippingZoneRegion {
    pub id: i64,
    pub shipping_zone_id: i64,
    pub country: Option<String>,
    pub state: Option<String>,
    pub postcode_from: Option<String>,
    pub postcode_to: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct ShippingMethod {
    pub id: i64,
    pub code: String,
    pub title: String,
    pub description: Option<String>,
    #[default]
    pub kind: String,
    #[default]
    pub shipping_zone_id: Option<i64>,
    #[default]
    pub amount_cents: i64,
    #[default]
    pub per_item_cents: i64,
    #[default]
    pub min_order_cents: Option<i64>,
    #[default]
    pub max_order_cents: Option<i64>,
    #[default]
    pub is_active: bool,
    #[default]
    pub position: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct ShippingRateTier {
    pub id: i64,
    pub shipping_method_id: i64,
    #[default]
    pub min_weight_grams: i64,
    #[default]
    pub max_weight_grams: Option<i64>,
    #[default]
    pub amount_cents: i64,
    #[default]
    pub position: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
