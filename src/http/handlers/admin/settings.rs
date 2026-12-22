use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::admin::ensure_permission;
use crate::models::{StoreSetting, User};

#[laravel::input]
#[validate(authenticated)]
pub struct SettingsForm {
    #[validate(required, max_length(120))]
    pub store_name: String,
    #[validate(max_length(300))]
    pub store_tagline: Option<String>,
    #[validate(required, email, max_length(255))]
    pub support_email: String,
    #[validate(required, max_length(3))]
    pub currency: String,
    #[validate(max_length(255))]
    pub stripe_publishable_key: Option<String>,
    #[validate(max_length(255))]
    pub stripe_secret_key: Option<String>,
    #[validate(max_length(255))]
    pub stripe_webhook_secret: Option<String>,
    #[serde(default)]
    pub tax_inclusive_prices: bool,
    #[validate(max_length(80))]
    pub store_country: Option<String>,
    #[serde(default = "default_reservation_ttl")]
    #[validate(min_value(1), max_value(8760))]
    pub reservation_ttl_hours: i64,
    #[serde(default = "default_offline_reservation_ttl")]
    #[validate(min_value(1), max_value(8760))]
    pub offline_reservation_ttl_hours: i64,
}

fn default_reservation_ttl() -> i64 {
    crate::inventory::RESERVATION_TTL_HOURS
}

fn default_offline_reservation_ttl() -> i64 {
    crate::inventory::OFFLINE_RESERVATION_TTL_HOURS
}

fn present(value: Option<String>) -> Option<String> {
    value.map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "settings.manage").await?;

    let stripe_secret_set = StoreSetting::stripe_secret_key().await.is_some()
        || !laravel::config()
            .section::<rupirate::cashier::CashierConfig>()
            .secret_key
            .is_empty();
    let stripe_webhook_secret_set = StoreSetting::stripe_webhook_secret().await.is_some()
        || !laravel::config()
            .section::<rupirate::cashier::CashierConfig>()
            .webhook_secret
            .is_empty();

    let settings = serde_json::json!({
        "store_name": StoreSetting::get_or("store_name", &laravel::config().app.name).await,
        "store_tagline": StoreSetting::get("store_tagline").await.unwrap_or_else(|| "A modern commerce experience built on Laravel Rust.".to_string()),
        "support_email": StoreSetting::get("support_email").await.unwrap_or_default(),
        "currency": StoreSetting::currency().await,
        "stripe_publishable_key": StoreSetting::stripe_publishable_key().await.unwrap_or_default(),
        "stripe_secret_set": stripe_secret_set,
        "stripe_webhook_secret_set": stripe_webhook_secret_set,
        "tax_inclusive_prices": crate::store_context::tax_inclusive_prices().await,
        "store_country": crate::store_context::store_country().await,
        "reservation_ttl_hours": crate::inventory::reservation_ttl_hours(false).await,
        "offline_reservation_ttl_hours": crate::inventory::reservation_ttl_hours(true).await,
    });

    Ok(inertia::render("Admin/Settings/Index", props! { settings }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<SettingsForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;

    StoreSetting::set("store_name", input.store_name.trim()).await?;
    StoreSetting::set("store_tagline", input.store_tagline.as_deref().unwrap_or("")).await?;
    StoreSetting::set("support_email", input.support_email.trim()).await?;
    StoreSetting::set("currency", &input.currency.trim().to_uppercase()).await?;
    StoreSetting::set(
        "stripe_publishable_key",
        input.stripe_publishable_key.as_deref().unwrap_or("").trim(),
    )
    .await?;
    if let Some(secret) = present(input.stripe_secret_key) {
        StoreSetting::set("stripe_secret_key", &secret).await?;
    }
    if let Some(secret) = present(input.stripe_webhook_secret) {
        StoreSetting::set("stripe_webhook_secret", &secret).await?;
    }

    StoreSetting::set(
        "tax_inclusive_prices",
        if input.tax_inclusive_prices { "1" } else { "0" },
    )
    .await?;
    StoreSetting::set("store_country", input.store_country.as_deref().unwrap_or("US").trim()).await?;
    StoreSetting::set("reservation_ttl_hours", &input.reservation_ttl_hours.to_string()).await?;
    StoreSetting::set(
        "offline_reservation_ttl_hours",
        &input.offline_reservation_ttl_hours.to_string(),
    )
    .await?;

    Ok(Redirect::to("/admin/settings").with("status", "Settings saved."))
}
