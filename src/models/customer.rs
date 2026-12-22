use laravel::model::model;
use laravel::time::Timestamp;

pub const GROUP_PRICE_KINDS: &[&str] = &["percent", "fixed"];
pub const REVIEW_STATUSES: &[&str] = &["pending", "approved", "rejected"];
pub const DELETION_STATUSES: &[&str] = &["pending", "approved", "rejected"];

#[model]
pub struct CustomerGroup {
    pub id: i64,
    pub name: String,
    pub code: String,
    #[default]
    pub description: Option<String>,
    #[default]
    pub is_default: bool,
    #[default]
    pub position: i64,
    #[default]
    pub loyalty_multiplier_bp: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct GroupPrice {
    pub id: i64,
    pub customer_group_id: i64,
    pub product_id: i64,
    #[default]
    pub kind: String,
    #[default]
    pub percent_basis_points: Option<i64>,
    #[default]
    pub price_cents: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl GroupPrice {
    /// Apply this rule to a base unit price. Percent rules round half-up
    /// to the nearest cent; fixed rules replace the price outright.
    pub fn apply(&self, base_cents: i64) -> i64 {
        match self.kind.as_str() {
            "fixed" => self.price_cents.unwrap_or(base_cents).max(0),
            _ => {
                let basis_points = self.percent_basis_points.unwrap_or(0).clamp(0, 10_000);
                let discount = (base_cents.saturating_mul(basis_points) + 5_000) / 10_000;
                (base_cents - discount).max(0)
            }
        }
    }
}

#[model]
pub struct WishlistItem {
    pub id: i64,
    pub user_id: i64,
    pub product_id: i64,
    #[default]
    pub variant_id: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct CompareItem {
    pub id: i64,
    #[default]
    pub user_id: Option<i64>,
    #[default]
    pub session_id: Option<String>,
    pub product_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct ProductReview {
    pub id: i64,
    pub product_id: i64,
    #[default]
    pub user_id: Option<i64>,
    pub author_name: String,
    pub rating: i64,
    #[default]
    pub title: Option<String>,
    pub body: String,
    #[default]
    pub status: String,
    #[default]
    pub is_verified_purchase: bool,
    #[default]
    pub helpful_count: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct ReviewHelpfulVote {
    pub id: i64,
    pub product_review_id: i64,
    #[default]
    pub user_id: Option<i64>,
    #[default]
    pub session_id: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct AccountDeletionRequest {
    pub id: i64,
    pub user_id: i64,
    #[default]
    pub reason: Option<String>,
    #[default]
    pub status: String,
    #[default]
    pub reviewed_by: Option<i64>,
    #[default]
    pub reviewed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct CookieConsent {
    pub id: i64,
    #[default]
    pub user_id: Option<i64>,
    #[default]
    pub session_id: Option<String>,
    #[default]
    pub analytics: bool,
    #[default]
    pub marketing: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
