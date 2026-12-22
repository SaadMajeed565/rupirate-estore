//! Admin theme picker + customization (Phase 6d). Theme definitions
//! live in `crate::themes`; this handler only persists the merchant's
//! choices (store-wide theme, per-channel assignment, logo text,
//! announcement bar, color-token overrides) and the preview session.

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::http::handlers::admin::ensure_permission;
use crate::models::{Channel, StoreSetting, User};
use crate::themes::{THEMES, is_theme_code, valid_hex_color};

#[laravel::input]
#[validate(authenticated)]
pub struct ChannelTheme {
    pub channel_id: i64,
    #[validate(max_length(40))]
    pub theme_code: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ThemeForm {
    #[validate(required, max_length(40))]
    pub theme_code: String,
    #[validate(required, max_length(120))]
    pub store_name: String,
    #[validate(max_length(60))]
    pub logo_text: Option<String>,
    #[validate(max_length(160))]
    pub announcement_text: Option<String>,
    #[validate(max_length(7))]
    pub theme_accent: Option<String>,
    #[validate(max_length(7))]
    pub theme_ink: Option<String>,
    #[validate(max_length(7))]
    pub theme_paper: Option<String>,
    #[serde(default)]
    pub channels: Vec<ChannelTheme>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ThemePreview {
    #[validate(max_length(40))]
    pub theme_code: Option<String>,
}

fn clean(value: Option<String>) -> String {
    value.map(|v| v.trim().to_string()).unwrap_or_default()
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    ensure_permission(&user, "settings.manage").await?;

    let themes: Vec<_> = THEMES
        .iter()
        .map(|theme| {
            json!({
                "code": theme.code,
                "name": theme.name,
                "description": theme.description,
                "headings": theme.headings,
                "radius": theme.radius,
                "tokens": {
                    "ink": theme.ink, "muted": theme.muted, "paper": theme.paper,
                    "sand": theme.sand, "line": theme.line, "moss": theme.accent,
                    "mossDark": theme.accent_dark, "clay": theme.clay,
                },
            })
        })
        .collect();
    let channels = Channel::query()
        .order_by(Channel::id.asc())
        .get()
        .await
        .unwrap_or_default();
    let settings = json!({
        "theme_code": StoreSetting::get_or("theme_code", THEMES[0].code).await,
        "store_name": StoreSetting::get_or("store_name", &laravel::config().app.name).await,
        "logo_text": StoreSetting::get("logo_text").await.unwrap_or_default(),
        "announcement_text": StoreSetting::get("announcement_text").await.unwrap_or_default(),
        "theme_accent": StoreSetting::get("theme_accent").await.unwrap_or_default(),
        "theme_ink": StoreSetting::get("theme_ink").await.unwrap_or_default(),
        "theme_paper": StoreSetting::get("theme_paper").await.unwrap_or_default(),
    });

    Ok(inertia::render(
        "Admin/Themes/Index",
        props! { themes, channels, settings },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ThemeForm>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;

    if !is_theme_code(input.theme_code.trim()) {
        invalid!(theme_code => "Choose one of the built-in themes.");
    }
    for (field, value) in [
        ("theme_accent", &input.theme_accent),
        ("theme_ink", &input.theme_ink),
        ("theme_paper", &input.theme_paper),
    ] {
        let value = clean(value.clone());
        if !value.is_empty() && !valid_hex_color(&value) {
            match field {
                "theme_accent" => invalid!(theme_accent => "Use a hex color like #1f6f5c, or leave blank."),
                "theme_ink" => invalid!(theme_ink => "Use a hex color like #1c1a17, or leave blank."),
                _ => invalid!(theme_paper => "Use a hex color like #faf8f4, or leave blank."),
            }
        }
    }
    for assignment in &input.channels {
        if let Some(code) = assignment
            .theme_code
            .as_deref()
            .map(str::trim)
            .filter(|c| !c.is_empty())
            && !is_theme_code(code)
        {
            invalid!(channels => "Channel themes must be built-in theme codes.");
        }
    }

    StoreSetting::set("theme_code", input.theme_code.trim()).await?;
    StoreSetting::set("store_name", input.store_name.trim()).await?;
    StoreSetting::set("logo_text", &clean(input.logo_text)).await?;
    StoreSetting::set("announcement_text", &clean(input.announcement_text)).await?;
    StoreSetting::set("theme_accent", &clean(input.theme_accent)).await?;
    StoreSetting::set("theme_ink", &clean(input.theme_ink)).await?;
    StoreSetting::set("theme_paper", &clean(input.theme_paper)).await?;

    for assignment in input.channels {
        if let Ok(Some(mut channel)) = Channel::find(assignment.channel_id).await {
            let theme_code = assignment
                .theme_code
                .map(|code| code.trim().to_string())
                .filter(|code| !code.is_empty());
            let _ = update!(channel { theme_code }).await;
        }
    }

    Ok(Redirect::to("/admin/content?tab=themes").with(
        "status",
        "Theme saved. Cached public pages pick it up when their cache entry expires.",
    ))
}

/// Preview a theme in this admin session only (empty code clears it).
/// The shared response cache vetoes preview responses, so guests never
/// see the previewed theme.
pub async fn preview(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<ThemePreview>,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;

    let code = clean(input.theme_code.clone());
    if !code.is_empty() && !is_theme_code(&code) {
        invalid!(theme_code => "Choose one of the built-in themes.");
    }
    if let Ok(session) = input.request().session() {
        session.put("theme_preview", code.clone());
    }
    if code.is_empty() {
        Ok(Redirect::to("/admin/content?tab=themes").with("status", "Theme preview cleared."))
    } else {
        Ok(Redirect::to("/").with(
            "status",
            "Previewing theme — only you see this. Clear it from Admin → Themes.",
        ))
    }
}
