use laravel::model::model;
use laravel::time::{Dates, Timestamp};

#[model]
pub struct Coupon {
    pub id: i64,
    pub code: String,
    #[default]
    pub kind: String,
    #[default]
    pub value: i64,
    #[default]
    pub min_order_cents: i64,
    pub usage_limit: Option<i64>,
    #[default]
    pub used_count: i64,
    #[default]
    pub is_active: bool,
    pub starts_at: Option<Timestamp>,
    pub ends_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Coupon {
    pub fn is_scheduled(&self) -> bool {
        self.starts_at.as_ref().is_some_and(Dates::is_future)
    }

    pub fn is_expired(&self) -> bool {
        self.ends_at.as_ref().is_some_and(Dates::is_past)
    }

    pub fn is_exhausted(&self) -> bool {
        self.usage_limit.is_some_and(|limit| self.used_count >= limit)
    }

    /// Why this coupon cannot be applied to an order with `subtotal_cents`, or `None` when it
    /// can.
    pub fn ineligibility_reason(&self, subtotal_cents: i64) -> Option<&'static str> {
        if !self.is_active {
            return Some("This coupon is not active.");
        }
        if self.is_scheduled() {
            return Some("This coupon is not active yet.");
        }
        if self.is_expired() {
            return Some("This coupon has expired.");
        }
        if self.is_exhausted() {
            return Some("This coupon has reached its usage limit.");
        }
        if subtotal_cents < self.min_order_cents {
            return Some("Your order does not meet the minimum for this coupon.");
        }
        None
    }

    pub fn is_eligible(&self, subtotal_cents: i64) -> bool {
        self.ineligibility_reason(subtotal_cents).is_none()
    }

    pub fn discount_cents(&self, subtotal_cents: i64) -> i64 {
        if !self.is_eligible(subtotal_cents) {
            return 0;
        }
        let discount = if self.kind == "fixed" {
            self.value
        } else {
            (subtotal_cents * self.value) / 100
        };
        discount.clamp(0, subtotal_cents)
    }
}
