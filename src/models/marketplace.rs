use laravel::model::model;
use laravel::time::Timestamp;

pub const SELLER_STATUSES: &[&str] = &["pending", "approved", "suspended", "rejected"];
pub const PRODUCT_APPROVAL_STATUSES: &[&str] = &["approved", "pending", "rejected"];
pub const COMMISSION_KINDS: &[&str] = &["commission", "reversal", "payout", "adjustment"];
pub const PAYOUT_STATUSES: &[&str] = &["requested", "approved", "paid", "rejected", "cancelled"];

#[model]
pub struct Seller {
    pub id: i64,
    pub user_id: i64,
    pub store_name: String,
    pub slug: String,
    #[default]
    pub description: Option<String>,
    #[default]
    pub email: Option<String>,
    #[default]
    pub phone: Option<String>,
    #[default]
    pub logo_url: Option<String>,
    #[default]
    pub payout_email: Option<String>,
    #[default]
    pub status: String,
    #[default]
    pub commission_basis_points: Option<i64>,
    #[default]
    pub balance_cents: i64,
    #[default]
    pub lifetime_earned_cents: i64,
    #[default]
    pub lifetime_paid_cents: i64,
    #[default]
    pub approved_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Seller {
    pub fn is_approved(&self) -> bool {
        self.status == "approved"
    }
}

#[model]
pub struct CategoryCommission {
    pub id: i64,
    pub category_id: i64,
    pub commission_basis_points: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct CommissionTransaction {
    pub id: i64,
    pub seller_id: i64,
    #[default]
    pub order_id: Option<i64>,
    #[default]
    pub order_item_id: Option<i64>,
    #[default]
    pub refund_id: Option<i64>,
    #[default]
    pub payout_id: Option<i64>,
    pub kind: String,
    #[default]
    pub gross_cents: i64,
    #[default]
    pub commission_basis_points: Option<i64>,
    #[default]
    pub commission_cents: i64,
    pub amount_cents: i64,
    pub balance_after: i64,
    #[default]
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct SellerPayout {
    pub id: i64,
    pub seller_id: i64,
    pub number: String,
    pub amount_cents: i64,
    #[default]
    pub currency: String,
    #[default]
    pub status: String,
    #[default]
    pub method: Option<String>,
    #[default]
    pub reference: Option<String>,
    #[default]
    pub note: Option<String>,
    #[default]
    pub processed_by: Option<i64>,
    #[default]
    pub approved_at: Option<Timestamp>,
    #[default]
    pub paid_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct SellerNotification {
    pub id: i64,
    pub seller_id: i64,
    pub kind: String,
    pub title: String,
    #[default]
    pub body: Option<String>,
    #[default]
    pub order_id: Option<i64>,
    #[default]
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
