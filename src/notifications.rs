//! Admin notifications, delivered through the framework's notification
//! system (mail channel). Queued so checkout never waits on mail.

use laravel::mail::{self, Address};
use laravel::notification::{self, ReceivesMail};

use crate::models::User;

impl ReceivesMail for User {
    fn mail_address(&self) -> Option<Address> {
        Some(Address::new(&self.email).with_name(&self.name))
    }
}

pub struct LowStock {
    pub product_name: String,
    pub sku: Option<String>,
    pub available: i64,
    pub threshold: i64,
}

#[laravel::notification]
impl LowStock {
    fn mail(&self, _user: &User) -> mail::Message {
        let sku = self.sku.as_deref().map(|sku| format!(" ({sku})")).unwrap_or_default();
        mail::Message::new()
            .subject(format!("Low stock: {}", self.product_name))
            .text(format!(
                "{}{} is low on stock: {} available (threshold {}). \
                 Review inventory in the admin panel.",
                self.product_name, sku, self.available, self.threshold
            ))
    }
}

/// Queue a low-stock alert to every admin user. Best-effort: a mail
/// failure must never fail the stock operation that triggered it.
pub async fn notify_admins_low_stock(product_name: String, sku: Option<String>, available: i64, threshold: i64) {
    let admins = User::query()
        .filter(User::role.eq("admin".to_string()))
        .get()
        .await
        .unwrap_or_default();
    if admins.is_empty() {
        return;
    }
    let alert = LowStock {
        product_name,
        sku,
        available,
        threshold,
    };
    if let Err(error) = notification::to(admins.as_slice()).queue(alert).await {
        tracing::warn!(%error, "failed to queue low-stock notification");
    }
}
