use laravel::model::model;
use laravel::time::Timestamp;

pub const BOOKING_STATUSES: &[&str] = &["reserved", "confirmed", "cancelled", "completed"];
pub const SUBSCRIPTION_STATUSES: &[&str] = &["trialing", "active", "paused", "past_due", "cancelled"];
pub const SUBSCRIPTION_INTERVALS: &[&str] = &["day", "week", "month", "year"];
pub const GIFT_CARD_STATUSES: &[&str] = &["active", "depleted", "void", "expired"];

#[model]
pub struct BookingSchedule {
    pub id: i64,
    pub product_id: i64,
    pub weekday: i64,
    pub start_time: String,
    pub end_time: String,
    #[default]
    pub slot_duration_minutes: i64,
    #[default]
    pub capacity: i64,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct BookingBlackout {
    pub id: i64,
    pub product_id: i64,
    pub date: String,
    #[default]
    pub reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct Booking {
    pub id: i64,
    #[default]
    pub order_id: Option<i64>,
    #[default]
    pub order_item_id: Option<i64>,
    pub product_id: i64,
    #[default]
    pub user_id: Option<i64>,
    pub customer_name: String,
    pub customer_email: String,
    pub slot_date: String,
    pub start_time: String,
    pub end_time: String,
    #[default]
    pub quantity: i64,
    #[default]
    pub status: String,
    #[default]
    pub reminder_sent_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct SubscriptionPlan {
    pub id: i64,
    pub product_id: i64,
    pub name: String,
    #[default]
    pub interval_unit: String,
    #[default]
    pub interval_count: i64,
    #[default]
    pub trial_days: i64,
    #[default]
    pub discount_basis_points: i64,
    #[default]
    pub is_active: bool,
    #[default]
    pub position: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl SubscriptionPlan {
    pub fn discounted_price(&self, unit_price_cents: i64) -> i64 {
        let discount = unit_price_cents * self.discount_basis_points.clamp(0, 10_000) / 10_000;
        (unit_price_cents - discount).max(0)
    }

    pub fn interval_label(&self) -> String {
        if self.interval_count <= 1 {
            format!("every {}", self.interval_unit)
        } else {
            format!("every {} {}s", self.interval_count, self.interval_unit)
        }
    }
}

#[model]
pub struct Subscription {
    pub id: i64,
    pub user_id: i64,
    pub product_id: i64,
    pub plan_id: i64,
    #[default]
    pub variant_id: Option<i64>,
    #[default]
    pub quantity: i64,
    #[default]
    pub status: String,
    pub unit_price_cents: i64,
    #[default]
    pub currency: String,
    #[default]
    pub payment_method_code: Option<String>,
    pub customer_name: String,
    pub customer_email: String,
    #[default]
    pub shipping_address: Option<String>,
    #[default]
    pub current_period_start: Option<Timestamp>,
    #[default]
    pub current_period_end: Option<Timestamp>,
    #[default]
    pub next_billing_at: Option<Timestamp>,
    #[default]
    pub trial_ends_at: Option<Timestamp>,
    #[default]
    pub cancelled_at: Option<Timestamp>,
    #[default]
    pub skip_next: bool,
    #[default]
    pub failed_attempts: i64,
    #[default]
    pub initial_order_id: Option<i64>,
    #[default]
    pub last_order_id: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct GiftCard {
    pub id: i64,
    pub code: String,
    pub initial_amount_cents: i64,
    pub balance_cents: i64,
    #[default]
    pub currency: String,
    #[default]
    pub status: String,
    #[default]
    pub purchaser_user_id: Option<i64>,
    #[default]
    pub recipient_email: Option<String>,
    #[default]
    pub recipient_name: Option<String>,
    #[default]
    pub message: Option<String>,
    #[default]
    pub deliver_at: Option<Timestamp>,
    #[default]
    pub delivered_at: Option<Timestamp>,
    #[default]
    pub expires_at: Option<Timestamp>,
    #[default]
    pub order_id: Option<i64>,
    #[default]
    pub order_item_id: Option<i64>,
    #[default]
    pub created_by_admin: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl GiftCard {
    pub fn is_redeemable(&self) -> bool {
        self.status == "active"
            && self.balance_cents > 0
            && !self
                .expires_at
                .as_ref()
                .is_some_and(|expires| *expires <= laravel::now().timestamp())
    }
}

#[model]
pub struct GiftCardTransaction {
    pub id: i64,
    pub gift_card_id: i64,
    #[default]
    pub order_id: Option<i64>,
    pub kind: String,
    pub amount_cents: i64,
    pub balance_after_cents: i64,
    #[default]
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
