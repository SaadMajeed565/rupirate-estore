use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::admin::ensure_admin;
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
    #[validate(required, min_value(0))]
    pub shipping_flat_cents: i64,
    #[validate(required, min_value(0))]
    pub free_shipping_over_cents: i64,
    #[serde(default)]
    pub stripe_enabled: bool,
    #[serde(default)]
    pub manual_payment_enabled: bool,
    #[validate(max_length(255))]
    pub stripe_publishable_key: Option<String>,
    #[validate(max_length(255))]
    pub stripe_secret_key: Option<String>,
    #[validate(max_length(255))]
    pub stripe_webhook_secret: Option<String>,
    #[validate(max_length(2000))]
    pub manual_payment_instructions: Option<String>,
}

fn present(value: Option<String>) -> Option<String> {
    value.map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_admin(&user).await?;

    let stripe_secret_set = StoreSetting::stripe_secret_key().await.is_some()
        || !laravel::config()
            .section::<rupirate_cashier::CashierConfig>()
            .secret_key
            .is_empty();
    let stripe_webhook_secret_set = StoreSetting::stripe_webhook_secret().await.is_some()
        || !laravel::config()
            .section::<rupirate_cashier::CashierConfig>()
            .webhook_secret
            .is_empty();

    let settings = serde_json::json!({
        "store_name": StoreSetting::get_or("store_name", &laravel::config().app.name).await,
        "store_tagline": StoreSetting::get("store_tagline").await.unwrap_or_else(|| "A modern commerce experience built on Laravel Rust.".to_string()),
        "support_email": StoreSetting::get("support_email").await.unwrap_or_default(),
        "currency": StoreSetting::currency().await,
        "shipping_flat_cents": StoreSetting::shipping_flat_cents().await,
        "free_shipping_over_cents": StoreSetting::free_shipping_over_cents().await,
        "stripe_enabled": StoreSetting::stripe_enabled().await,
        "manual_payment_enabled": StoreSetting::manual_payment_enabled().await,
        "stripe_publishable_key": StoreSetting::stripe_publishable_key().await.unwrap_or_default(),
        "stripe_secret_set": stripe_secret_set,
        "stripe_webhook_secret_set": stripe_webhook_secret_set,
        "manual_payment_instructions": StoreSetting::manual_payment_instructions().await,
    });

    Ok(inertia::render("Admin/Settings/Index", props! { settings }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<SettingsForm>,
) -> laravel::Result<Redirect> {
    ensure_admin(&user).await?;

    StoreSetting::set("store_name", input.store_name.trim()).await?;
    StoreSetting::set("store_tagline", input.store_tagline.as_deref().unwrap_or("")).await?;
    StoreSetting::set("support_email", input.support_email.trim()).await?;
    StoreSetting::set("currency", &input.currency.trim().to_uppercase()).await?;
    StoreSetting::set("shipping_flat_cents", &input.shipping_flat_cents.to_string()).await?;
    StoreSetting::set("free_shipping_over_cents", &input.free_shipping_over_cents.to_string()).await?;
    StoreSetting::set("stripe_enabled", if input.stripe_enabled { "1" } else { "0" }).await?;
    StoreSetting::set(
        "manual_payment_enabled",
        if input.manual_payment_enabled { "1" } else { "0" },
    )
    .await?;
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
        "manual_payment_instructions",
        input.manual_payment_instructions.as_deref().unwrap_or("").trim(),
    )
    .await?;

    Ok(Redirect::to("/admin/settings").with("status", "Settings saved."))
}
