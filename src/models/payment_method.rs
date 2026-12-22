use laravel::model::model;
use laravel::time::Timestamp;

pub const PAYMENT_KINDS: &[&str] = &["stripe", "manual", "cod", "paddle", "company_credit"];

/// Registry codes seeded for every store. Admins can rename, reorder,
/// enable/disable and edit instructions, but these rows are not deletable:
/// checkout flows key off their kind.
pub const BUILTIN_PAYMENT_CODES: &[&str] = &["stripe", "bank_transfer", "cod", "paddle"];

#[model]
pub struct PaymentMethod {
    pub id: i64,
    pub code: String,
    pub title: String,
    pub description: Option<String>,
    pub instructions: Option<String>,
    #[default]
    pub kind: String,
    #[default]
    pub is_enabled: bool,
    #[default]
    pub position: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl PaymentMethod {
    pub fn is_builtin(&self) -> bool {
        BUILTIN_PAYMENT_CODES.contains(&self.code.as_str())
    }

    /// Offline methods place the order as pending / unpaid; an admin (or
    /// delivery) confirms payment later.
    pub fn is_offline(&self) -> bool {
        matches!(self.kind.as_str(), "manual" | "cod" | "company_credit")
    }
}
