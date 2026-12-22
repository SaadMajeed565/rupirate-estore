//! Storefront themes (Phase 6d).
//!
//! Two built-in themes ship with the store. A theme is a token set
//! (colors + heading style + corner radius) applied as CSS custom
//! properties by the storefront layout, so every page re-skins without
//! per-page code. Resolution order: admin preview (`?theme_preview=`)
//! -> the current channel's `theme_code` -> the store-wide
//! `theme_code` setting -> the default theme. Merchant customization
//! (logo text, announcement bar, accent/ink/paper color overrides)
//! lives in store settings and layers over the chosen theme's tokens.
//! No rupirate package owns storefront theming, so this is store
//! domain code on top of the settings store.

use serde_json::{Value, json};

use crate::models::{Channel, StoreSetting};

pub struct Theme {
    pub code: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub ink: &'static str,
    pub muted: &'static str,
    pub paper: &'static str,
    pub sand: &'static str,
    pub line: &'static str,
    pub accent: &'static str,
    pub accent_dark: &'static str,
    pub clay: &'static str,
    pub surface: &'static str,
    pub panel: &'static str,
    pub canvas: &'static str,
    /// "serif" (editorial headings) or "sans" (grotesque headings).
    pub headings: &'static str,
    /// Corner radius token for cards/buttons, e.g. "2px" or "10px".
    pub radius: &'static str,
}

pub const THEMES: &[Theme] = &[
    Theme {
        code: "atelier",
        name: "Atelier",
        description: "Warm paper, deep moss accent, serif headings. The original Rupirate storefront.",
        ink: "#1c1a17",
        muted: "#6b6760",
        paper: "#faf8f4",
        sand: "#f1ede7",
        line: "#e6e1d9",
        accent: "#1f6f5c",
        accent_dark: "#185747",
        clay: "#c96b4f",
        surface: "#fffdfa",
        panel: "#fbf8f3",
        canvas: "#f4f1eb",
        headings: "serif",
        radius: "2px",
    },
    Theme {
        code: "harbor",
        name: "Harbor",
        description: "Cool white, slate ink, harbor-blue accent, sans headings and softer corners.",
        ink: "#16202b",
        muted: "#5c6b7a",
        paper: "#f7f9fb",
        sand: "#e8eef3",
        line: "#d8e1e9",
        accent: "#1d5c8a",
        accent_dark: "#164a70",
        clay: "#b4552d",
        surface: "#ffffff",
        panel: "#edf2f6",
        canvas: "#e3ebf1",
        headings: "sans",
        radius: "10px",
    },
];

pub fn theme(code: &str) -> Option<&'static Theme> {
    THEMES.iter().find(|theme| theme.code == code)
}

pub fn is_theme_code(code: &str) -> bool {
    theme(code).is_some()
}

/// `#rgb` / `#rrggbb` only — overrides land in a style attribute, so
/// anything else is refused rather than sanitized.
pub fn valid_hex_color(value: &str) -> bool {
    let hex = value.trim().strip_prefix('#').unwrap_or_default();
    (hex.len() == 3 || hex.len() == 6) && hex.chars().all(|c| c.is_ascii_hexdigit())
}

fn override_color(setting: Option<String>, fallback: &str) -> String {
    match setting {
        Some(value) if valid_hex_color(&value) => value.trim().to_string(),
        _ => fallback.to_string(),
    }
}

/// The resolved storefront appearance shared with every Inertia page.
pub async fn shared_theme(channel: Option<&Channel>, preview_code: Option<&str>) -> Value {
    let channel_code = channel.and_then(|channel| channel.theme_code.clone());
    let global_code = StoreSetting::get("theme_code").await;
    let code = preview_code
        .filter(|code| is_theme_code(code))
        .map(str::to_string)
        .or_else(|| channel_code.filter(|code| is_theme_code(code)))
        .or_else(|| global_code.filter(|code| is_theme_code(code)))
        .unwrap_or_else(|| THEMES[0].code.to_string());
    let theme = theme(&code).unwrap_or(&THEMES[0]);

    let accent = override_color(StoreSetting::get("theme_accent").await, theme.accent);
    let ink = override_color(StoreSetting::get("theme_ink").await, theme.ink);
    let paper = override_color(StoreSetting::get("theme_paper").await, theme.paper);
    let logo_text = StoreSetting::get("logo_text")
        .await
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let announcement = StoreSetting::get("announcement_text")
        .await
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());

    json!({
        "code": theme.code,
        "name": theme.name,
        "headings": theme.headings,
        "radius": theme.radius,
        "preview": preview_code.is_some_and(is_theme_code),
        "logoText": logo_text,
        "announcement": announcement,
        "tokens": {
            "ink": ink,
            "muted": theme.muted,
            "paper": paper,
            "sand": theme.sand,
            "line": theme.line,
            "moss": accent,
            "mossDark": theme.accent_dark,
            "clay": theme.clay,
            "surface": theme.surface,
            "panel": theme.panel,
            "canvas": theme.canvas,
        },
    })
}
