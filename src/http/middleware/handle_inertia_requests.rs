use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::http::handlers::customers;
use crate::models::{Cart, CartItem, Category, CompanyMember, CompareItem, Product, Quote, Seller, StoreSetting, User};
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
        // Header discovery: top-level active categories visible in this
        // channel (translated), plus the gift-card product when one is live.
        let nav_categories = Category::query()
            .filter(Category::is_active.eq(true))
            .order_by(Category::position.asc())
            .get()
            .await
            .unwrap_or_default();
        let nav_categories = store_context::channel_visible_categories(context.channel.as_ref(), nav_categories).await;
        let nav_categories = store_context::translate_categories(&context.locale_code, nav_categories).await;
        let nav_categories: Vec<serde_json::Value> = nav_categories
            .iter()
            .filter(|category| category.parent_id.is_none())
            .take(8)
            .map(|category| serde_json::json!({ "name": category.name, "slug": category.slug }))
            .collect();
        let gift_card_slug = Product::query()
            .filter(
                Product::is_active.eq(true)
                    & Product::approval_status.eq("approved".to_string())
                    & Product::product_type.eq("gift_card".to_string()),
            )
            .get()
            .await
            .unwrap_or_default()
            .into_iter()
            .next()
            .map(|product| product.slug);
        // Account IA: which Business/Seller entries the panel nav should
        // show. Only computed on panel routes; retail customers get a
        // single join entry instead of Company/Quotes/Seller items.
        let path = request.path().to_string();
        let account_nav = if path.starts_with("/account") || path.starts_with("/seller") {
            match request.user::<User>().await {
                Ok(Some(user)) => {
                    let member = CompanyMember::query()
                        .filter(CompanyMember::user_id.eq(user.id) & CompanyMember::is_active.eq(true))
                        .get()
                        .await
                        .unwrap_or_default()
                        .into_iter()
                        .next();
                    let seller = Seller::query()
                        .filter(Seller::user_id.eq(user.id))
                        .get()
                        .await
                        .unwrap_or_default()
                        .into_iter()
                        .next();
                    let quote_count = Quote::query()
                        .filter(Quote::user_id.eq(user.id))
                        .count()
                        .await
                        .unwrap_or(0);
                    serde_json::json!({
                        "company": member.is_some(),
                        "companyRole": member.as_ref().map(|member| member.role.clone()),
                        "sellerStatus": seller.as_ref().map(|seller| seller.status.clone()),
                        "quoteCount": quote_count,
                    })
                }
                _ => serde_json::Value::Null,
            }
        } else {
            serde_json::Value::Null
        };
        // Admin cockpit: pending-work badge counts, only on admin routes
        // and only for users with admin access.
        let admin_badges = if path.starts_with("/admin") {
            match request.user::<User>().await {
                Ok(Some(user)) if crate::http::handlers::admin::has_admin_access(&user).await => {
                    crate::http::handlers::admin::attention_counts(user.id).await
                }
                _ => serde_json::Value::Null,
            }
        } else {
            serde_json::Value::Null
        };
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
            navCategories => nav_categories,
            giftCardSlug => gift_card_slug,
            accountNav => account_nav,
            adminBadges => admin_badges,
            theme,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
