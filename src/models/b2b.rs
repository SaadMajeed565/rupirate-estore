use laravel::model::model;
use laravel::time::Timestamp;

pub const LOYALTY_KINDS: &[&str] = &["earn", "redeem", "expire", "adjust", "reverse", "restore"];
pub const COMPANY_ROLES: &[&str] = &["buyer", "approver", "admin"];
pub const QUOTE_STATUSES: &[&str] = &["requested", "quoted", "accepted", "rejected", "expired", "converted"];
pub const APPROVAL_STATUSES: &[&str] = &["not_required", "pending", "approved", "rejected"];

#[model]
pub struct LoyaltyAccount {
    pub id: i64,
    pub user_id: i64,
    #[default]
    pub points_balance: i64,
    #[default]
    pub lifetime_earned: i64,
    #[default]
    pub lifetime_redeemed: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct LoyaltyTransaction {
    pub id: i64,
    pub user_id: i64,
    #[default]
    pub order_id: Option<i64>,
    #[default]
    pub refund_id: Option<i64>,
    pub kind: String,
    pub points: i64,
    pub balance_after: i64,
    #[default]
    pub remaining_points: i64,
    #[default]
    pub expires_at: Option<Timestamp>,
    #[default]
    pub expiry_notified_at: Option<Timestamp>,
    #[default]
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct Company {
    pub id: i64,
    pub name: String,
    pub code: String,
    #[default]
    pub tax_id: Option<String>,
    #[default]
    pub email: Option<String>,
    #[default]
    pub phone: Option<String>,
    #[default]
    pub billing_address: Option<String>,
    #[default]
    pub shipping_address: Option<String>,
    #[default]
    pub credit_limit_cents: i64,
    #[default]
    pub payment_terms_days: i64,
    #[default]
    pub approval_threshold_cents: Option<i64>,
    #[default]
    pub customer_group_id: Option<i64>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Company {
    pub fn credit_enabled(&self) -> bool {
        self.is_active && self.credit_limit_cents > 0
    }
}

#[model]
pub struct CompanyMember {
    pub id: i64,
    pub company_id: i64,
    pub user_id: i64,
    #[default]
    pub role: String,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl CompanyMember {
    pub fn can_approve(&self) -> bool {
        matches!(self.role.as_str(), "approver" | "admin")
    }

    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }
}

#[model]
pub struct TierPrice {
    pub id: i64,
    pub product_id: i64,
    #[default]
    pub customer_group_id: Option<i64>,
    #[default]
    pub company_id: Option<i64>,
    #[default]
    pub min_quantity: i64,
    #[default]
    pub price_cents: Option<i64>,
    #[default]
    pub percent_basis_points: Option<i64>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl TierPrice {
    /// Unit price this tier gives for a base (post-group) price.
    pub fn apply(&self, base_cents: i64) -> i64 {
        if let Some(price) = self.price_cents {
            return price.max(0);
        }
        let basis_points = self.percent_basis_points.unwrap_or(0).clamp(0, 10_000);
        let discount = (base_cents.saturating_mul(basis_points) + 5_000) / 10_000;
        (base_cents - discount).max(0)
    }

    pub fn applies_to(&self, group_id: Option<i64>, company_id: Option<i64>) -> bool {
        if let Some(required) = self.customer_group_id
            && Some(required) != group_id
        {
            return false;
        }
        if let Some(required) = self.company_id
            && Some(required) != company_id
        {
            return false;
        }
        true
    }
}

#[model]
pub struct Quote {
    pub id: i64,
    pub number: String,
    #[default]
    pub company_id: Option<i64>,
    pub user_id: i64,
    pub customer_name: String,
    pub customer_email: String,
    #[default]
    pub status: String,
    #[default]
    pub message: Option<String>,
    #[default]
    pub admin_note: Option<String>,
    #[default]
    pub currency: String,
    #[default]
    pub subtotal_cents: i64,
    #[default]
    pub discount_cents: i64,
    #[default]
    pub shipping_cents: i64,
    #[default]
    pub tax_cents: i64,
    #[default]
    pub total_cents: i64,
    #[default]
    pub valid_until: Option<Timestamp>,
    #[default]
    pub order_id: Option<i64>,
    #[default]
    pub responded_by: Option<i64>,
    #[default]
    pub responded_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Quote {
    pub fn is_expired(&self) -> bool {
        self.status == "expired"
            || (self.status == "quoted"
                && self
                    .valid_until
                    .as_ref()
                    .is_some_and(|until| *until <= laravel::now().timestamp()))
    }
}

#[model]
pub struct QuoteItem {
    pub id: i64,
    pub quote_id: i64,
    #[default]
    pub product_id: Option<i64>,
    #[default]
    pub variant_id: Option<i64>,
    pub name: String,
    #[default]
    pub sku: Option<String>,
    #[default]
    pub quantity: i64,
    #[default]
    pub requested_unit_price_cents: i64,
    #[default]
    pub unit_price_cents: Option<i64>,
    #[default]
    pub line_total_cents: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
