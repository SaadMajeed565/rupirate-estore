use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::http::handlers::customers;
use crate::models::{Cart, CartItem, CompareItem, StoreSetting};
use crate::store_context;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let cart_count = if let Ok(session) = request.session() {
            let session_id = session.id().to_string();
            let carts = Cart::query()
                .filter(Cart::session_id.eq(session_id))
                .get()
                .await
                .unwrap_or_default();
            if let Some(cart) = carts.into_iter().next() {
                CartItem::query()
                    .filter(CartItem::cart_id.eq(cart.id))
                    .count()
                    .await
                    .unwrap_or(0)
            } else {
                0
            }
        } else {
            0
        };

        let name = StoreSetting::get_or("store_name", &laravel::config().app.name).await;
        let context = store_context::resolve(request).await;
        let currency = context.currency.code.clone();
        let base_currency = context.base_currency.code.clone();
        let exchange_rate: f64 = context.exchange_rate().parse().unwrap_or(1.0);
        let channel = context
            .channel
            .as_ref()
            .map(|channel| serde_json::json!({ "id": channel.id, "name": channel.name, "code": channel.code }));
        let locales: Vec<serde_json::Value> = context
            .locales
            .iter()
            .map(
                |locale| serde_json::json!({ "code": locale.code, "name": locale.name, "direction": locale.direction }),
            )
            .collect();
        let currencies: Vec<serde_json::Value> = context
            .currencies
            .iter()
            .map(|currency| {
                serde_json::json!({ "code": currency.code, "name": currency.name, "symbol": currency.symbol })
            })
            .collect();
        let free_shipping_over_cents = crate::checkout_methods::free_shipping_threshold_cents().await;
        let footer_pages: Vec<serde_json::Value> =
            crate::marketing::footer_pages(context.channel.as_ref().map(|channel| channel.id), &context.locale_code)
                .await
                .into_iter()
                .map(|page| serde_json::json!({ "slug": page.slug, "title": page.title }))
                .collect();
        let preview_code = request
            .session()
            .ok()
            .and_then(|session| session.get::<String>("theme_preview"))
            .filter(|code| crate::themes::is_theme_code(code));
        let theme = crate::themes::shared_theme(context.channel.as_ref(), preview_code.as_deref()).await;
        let compare_count = if let Ok(session) = request.session() {
            CompareItem::query()
                .filter(CompareItem::session_id.eq(Some(session.id().to_string())))
                .count()
                .await
                .unwrap_or(0)
        } else {
            0
        };

        Ok(props! {
            name => name,
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            apiTokenOnce => request.session().ok().and_then(|session| session.get::<String>("api_token_once")),
            webhookSecretOnce => request.session().ok().and_then(|session| session.get::<String>("webhook_secret_once")),
            currency,
            baseCurrency => base_currency,
            exchangeRate => exchange_rate,
            channel,
            locale => context.locale_code.clone(),
            direction => context.direction.clone(),
            locales,
            currencies,
            freeShippingOverCents => free_shipping_over_cents,
            "auth.user" => None::<serde_json::Value>,
            "cart.count" => cart_count,
            compareCount => compare_count,
            cookieConsent => customers::consent_from_cookie(request),
            footerPages => footer_pages,
            theme,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
