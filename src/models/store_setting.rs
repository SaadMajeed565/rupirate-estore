use laravel::model::{create, model, update};
use laravel::time::Timestamp;

#[model]
pub struct StoreSetting {
    pub id: i64,
    pub key: String,
    pub value: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl StoreSetting {
    pub async fn get(key: &str) -> Option<String> {
        Self::query()
            .filter(Self::key.eq(key.to_string()))
            .first()
            .await
            .ok()
            .flatten()
            .and_then(|setting| setting.value)
    }

    pub async fn get_or(key: &str, default: &str) -> String {
        Self::get(key)
            .await
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| default.to_string())
    }

    pub async fn get_i64(key: &str, default: i64) -> i64 {
        Self::get(key)
            .await
            .and_then(|value| value.trim().parse::<i64>().ok())
            .unwrap_or(default)
    }

    pub async fn set(key: &str, value: &str) -> laravel::Result<()> {
        let _ = rupirate::settings::validate_key(key);
        let existing = Self::query().filter(Self::key.eq(key.to_string())).first().await?;

        if let Some(mut setting) = existing {
            let value = Some(value.to_string());
            update!(setting { value }).await?;
        } else {
            let _ = create!(StoreSetting {
                key: key.to_string(),
                value: Some(value.to_string()),
            })
            .await?;
        }

        Ok(())
    }

    pub async fn shipping_flat_cents() -> i64 {
        Self::get_i64("shipping_flat_cents", 999).await
    }

    pub async fn free_shipping_over_cents() -> i64 {
        Self::get_i64("free_shipping_over_cents", 7500).await
    }

    pub async fn currency() -> String {
        Self::get_or("currency", "USD").await
    }

    pub async fn stripe_secret_key() -> Option<String> {
        Self::get("stripe_secret_key")
            .await
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
    }

    pub async fn stripe_webhook_secret() -> Option<String> {
        Self::get("stripe_webhook_secret")
            .await
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
    }

    pub async fn stripe_publishable_key() -> Option<String> {
        Self::get("stripe_publishable_key")
            .await
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
    }

    pub async fn manual_payment_enabled() -> bool {
        Self::get("manual_payment_enabled")
            .await
            .map(|v| matches!(v.trim(), "1" | "true" | "yes" | "on"))
            .unwrap_or(true)
    }

    pub async fn stripe_enabled() -> bool {
        Self::get("stripe_enabled")
            .await
            .map(|v| matches!(v.trim(), "1" | "true" | "yes" | "on"))
            .unwrap_or(true)
    }

    pub async fn manual_payment_instructions() -> String {
        Self::get_or(
            "manual_payment_instructions",
            "Pay on delivery or contact support to complete payment manually.",
        )
        .await
    }
}
