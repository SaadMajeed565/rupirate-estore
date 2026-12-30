//! Admin developer tools (Phase 5a): API tokens, webhook endpoints
//! and the API reference page.
//!
//! Tokens are framework personal access tokens issued to the
//! signed-in admin; the plaintext is flashed once and never stored.
//! Abilities are token scopes (strings unchanged from the retired
//! rupirate-sanctum); an empty scope list is never issued, because
//! a framework token with no scopes would allow everything.
//! Webhook signing/retries are the facade `webhook` sender; endpoint
//! secrets are shown once when generated and never returned again.

use laravel::auth::{Authenticated, PersonalAccessToken};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::validation::invalid;
use serde_json::json;

use crate::http::handlers::admin::ensure_permission;
use crate::http::handlers::api::API_ABILITIES;
use crate::models::{User, WEBHOOK_EVENTS, WebhookDelivery, WebhookEndpoint};

// ------------------------------------------------------------------- tokens

pub async fn tokens_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "ops.manage").await?;
    let tokens = PersonalAccessToken::of(&user).await?;
    let tokens: Vec<_> = tokens
        .iter()
        .map(|token| {
            json!({
                "id": token.id,
                "name": token.name,
                "abilities": serde_json::to_value(&token.scopes).unwrap_or_else(|_| json!([])),
                "last_used_at": token.last_used_at.as_ref().map(|at| at.to_string()),
                "expires_at": token.expires_at.as_ref().map(|at| at.to_string()),
                "created_at": token.created_at.to_string(),
            })
        })
        .collect();
    Ok(inertia::render(
        "Admin/Developers/Tokens",
        props! { tokens, abilities => API_ABILITIES },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct TokenForm {
    #[validate(required, max_length(255))]
    pub name: String,
    #[serde(default)]
    pub abilities: Vec<String>,
    pub expires_in_days: Option<i64>,
}

pub async fn tokens_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<TokenForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "ops.manage").await?;
    let abilities: Vec<&str> = API_ABILITIES
        .iter()
        .copied()
        .filter(|ability| input.abilities.iter().any(|chosen| chosen == ability))
        .collect();
    if abilities.is_empty() {
        invalid!(abilities => "Choose at least one ability.");
    }
    // Always pass the explicit scope list: omitting scopes (or an
    // empty list copied through) must never mint an all-access token.
    let mut pending = PersonalAccessToken::create(&user, input.name.trim()).scopes(abilities);
    if let Some(days) = input.expires_in_days.filter(|days| *days > 0) {
        pending = pending.expires_in(days.clamp(1, 3650).days());
    }
    let created = pending.await?;
    Ok(Redirect::to("/admin/developers?tab=tokens")
        .with("status", "API token created. Copy it now — it will not be shown again.")
        .with("api_token_once", created.plain_text().to_string()))
}

pub async fn tokens_destroy(
    Authenticated(user): Authenticated<User>,
    Params(token_id): Params<i64>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "ops.manage").await?;
    if let Some(token) = PersonalAccessToken::find(&user, token_id).await? {
        token.revoke().await?;
    }
    Ok(Redirect::to("/admin/developers?tab=tokens").with("status", "API token revoked."))
}

// ----------------------------------------------------------------- webhooks

fn endpoint_json(endpoint: &WebhookEndpoint) -> serde_json::Value {
    json!({
        "id": endpoint.id,
        "name": endpoint.name,
        "url": endpoint.url,
        "events": endpoint.events_list(),
        "is_active": endpoint.is_active,
        "created_at": endpoint.created_at.to_string(),
        "updated_at": endpoint.updated_at.to_string(),
    })
}

pub async fn webhooks_index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "ops.manage").await?;
    let endpoints = WebhookEndpoint::query()
        .order_by(WebhookEndpoint::id.asc())
        .get()
        .await
        .unwrap_or_default();
    let deliveries = WebhookDelivery::query()
        .order_by(WebhookDelivery::created_at.desc())
        .order_by(WebhookDelivery::id.desc())
        .limit(50)
        .get()
        .await
        .unwrap_or_default();
    let deliveries: Vec<_> = deliveries
        .iter()
        .map(|delivery| {
            json!({
                "id": delivery.id,
                "webhook_endpoint_id": delivery.webhook_endpoint_id,
                "endpoint_name": endpoints
                    .iter()
                    .find(|endpoint| endpoint.id == delivery.webhook_endpoint_id)
                    .map(|endpoint| endpoint.name.clone()),
                "delivery_id": delivery.delivery_id,
                "event": delivery.event,
                "status": delivery.status,
                "attempts": delivery.attempts,
                "response_status": delivery.response_status,
                "error": delivery.error,
                "last_attempt_at": delivery.last_attempt_at.as_ref().map(|at| at.to_string()),
                "created_at": delivery.created_at.to_string(),
            })
        })
        .collect();
    Ok(inertia::render(
        "Admin/Developers/Webhooks",
        props! {
            endpoints => endpoints.iter().map(endpoint_json).collect::<Vec<_>>(),
            deliveries,
            events => WEBHOOK_EVENTS,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct WebhookForm {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, max_length(2048))]
    pub url: String,
    /// Leave blank to generate one (shown once), or to keep the
    /// current secret when editing.
    #[validate(max_length(512))]
    pub secret: Option<String>,
    #[serde(default)]
    pub events: Vec<String>,
    #[serde(default)]
    pub is_active: bool,
}

fn valid_webhook_form(input: &WebhookForm) -> laravel::Result<Vec<String>> {
    let url = input.url.trim();
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        invalid!(url => "Enter a full http(s) URL.");
    }
    let events: Vec<String> = WEBHOOK_EVENTS
        .iter()
        .filter(|event| input.events.iter().any(|chosen| chosen == *event))
        .map(|event| event.to_string())
        .collect();
    if events.is_empty() {
        invalid!(events => "Choose at least one event.");
    }
    if let Some(secret) = input.secret.as_deref().map(str::trim).filter(|s| !s.is_empty())
        && secret.len() < 16
    {
        invalid!(secret => "The signing secret must be at least 16 characters.");
    }
    Ok(events)
}

pub async fn webhooks_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<WebhookForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "ops.manage").await?;
    let events = valid_webhook_form(&input)?;
    let provided = input
        .secret
        .as_deref()
        .map(str::trim)
        .filter(|secret| !secret.is_empty())
        .map(str::to_string);
    let generated = provided.is_none();
    let secret = provided.unwrap_or_else(|| laravel::str::random(40));
    create!(WebhookEndpoint {
        name: input.name.trim().to_string(),
        url: input.url.trim().to_string(),
        secret: secret.clone(),
        events: serde_json::to_string(&events).unwrap_or_else(|_| "[]".to_string()),
        is_active: input.is_active,
    })
    .await?;
    let redirect = Redirect::to("/admin/developers?tab=webhooks").with("status", "Webhook endpoint created.");
    Ok(if generated {
        redirect.with("webhook_secret_once", secret)
    } else {
        redirect
    })
}

pub async fn webhooks_update(
    Authenticated(user): Authenticated<User>,
    mut endpoint: WebhookEndpoint,
    Valid(input): Valid<WebhookForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "ops.manage").await?;
    let events = valid_webhook_form(&input)?;
    let name = input.name.trim().to_string();
    let url = input.url.trim().to_string();
    let secret = input
        .secret
        .as_deref()
        .map(str::trim)
        .filter(|secret| !secret.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| endpoint.secret.clone());
    let events = serde_json::to_string(&events).unwrap_or_else(|_| "[]".to_string());
    let is_active = input.is_active;
    update!(endpoint {
        name,
        url,
        secret,
        events,
        is_active
    })
    .await?;
    Ok(Redirect::to("/admin/developers?tab=webhooks").with("status", "Webhook endpoint updated."))
}

pub async fn webhooks_destroy(
    Authenticated(user): Authenticated<User>,
    endpoint: WebhookEndpoint,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "ops.manage").await?;
    endpoint.delete().await?;
    Ok(Redirect::to("/admin/developers?tab=webhooks").with("status", "Webhook endpoint deleted."))
}

pub async fn webhooks_test(
    Authenticated(user): Authenticated<User>,
    endpoint: WebhookEndpoint,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "ops.manage").await?;
    crate::webhooks::queue_delivery(
        &endpoint,
        "webhook.test",
        json!({ "message": "Test delivery from the store admin." }),
    )
    .await?;
    Ok(Redirect::to("/admin/developers?tab=webhooks")
        .with("status", "Test delivery queued. Check the delivery log below."))
}

// --------------------------------------------------------------------- docs

pub async fn docs(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "ops.manage").await?;
    Ok(inertia::render(
        "Admin/Developers/Docs",
        props! { abilities => API_ABILITIES, events => WEBHOOK_EVENTS },
    ))
}
