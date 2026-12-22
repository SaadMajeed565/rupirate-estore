//! Merged admin hubs: one nav item, tabs over the old pages.
//!
//! Each hub route dispatches on `?tab=` to the original page handler,
//! so props and permission checks are exactly what the old page had.
//! Old page URLs redirect to their tab — after the same permission
//! check the page itself made, so unauthorized staff still get 403
//! rather than a redirect that leaks the new location.

use laravel::auth::Authenticated;
use laravel::inertia::Page;
use laravel::prelude::*;
use rupirate::sanctum::Sanctum;

use crate::http::handlers::admin::{
    attributes, coupons, customer_groups, customers, developers, ensure_admin_access, ensure_permission, extensions,
    families, marketing, platform, shipping, themes,
};
use crate::models::{
    AttributeFamily, Brand, Channel, CustomerGroup, PaymentMethod, ShippingZone, StoreCurrency, StoreLocale,
    TaxCategory, User,
};

#[laravel::query]
pub struct HubQuery {
    pub tab: Option<String>,
    #[validate(max_length(100))]
    pub q: Option<String>,
    #[validate(max_length(100))]
    pub kind: Option<String>,
    #[validate(max_length(100))]
    pub status: Option<String>,
    #[validate(max_length(100))]
    pub role: Option<String>,
    #[validate(max_length(100))]
    pub sort: Option<String>,
}

fn tab<'a>(query: &'a HubQuery, allowed: &[&str], fallback: &'a str) -> &'a str {
    match query.tab.as_deref() {
        Some(tab) if allowed.contains(&tab) => tab,
        _ => fallback,
    }
}

pub async fn catalog_structure(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<HubQuery>,
) -> laravel::Result<Page> {
    match tab(&query, &["attributes", "families"], "attributes") {
        "families" => {
            families::index(
                Authenticated(user),
                Query(families::FamilyFilters {
                    q: query.q,
                    sort: query.sort,
                }),
            )
            .await
        }
        _ => {
            attributes::index(
                Authenticated(user),
                Query(attributes::AttributeFilters {
                    q: query.q,
                    kind: query.kind,
                    sort: query.sort,
                }),
            )
            .await
        }
    }
}

pub async fn shipping_hub(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<HubQuery>,
) -> laravel::Result<Page> {
    match tab(&query, &["methods", "zones"], "methods") {
        "zones" => shipping::zones_index(Authenticated(user)).await,
        _ => shipping::methods_index(Authenticated(user)).await,
    }
}

pub async fn markets(Authenticated(user): Authenticated<User>, Query(query): Query<HubQuery>) -> laravel::Result<Page> {
    match tab(&query, &["channels", "locales", "currencies"], "channels") {
        "locales" => platform::locales_index(Authenticated(user)).await,
        "currencies" => platform::currencies_index(Authenticated(user)).await,
        _ => platform::channels_index(Authenticated(user)).await,
    }
}

pub async fn content(Authenticated(user): Authenticated<User>, Query(query): Query<HubQuery>) -> laravel::Result<Page> {
    match tab(&query, &["pages", "blocks", "banners", "themes"], "pages") {
        "blocks" => marketing::blocks_index(Authenticated(user)).await,
        "banners" => marketing::banners_index(Authenticated(user)).await,
        "themes" => themes::index(Authenticated(user)).await,
        _ => marketing::pages_index(Authenticated(user)).await,
    }
}

pub async fn email(Authenticated(user): Authenticated<User>, Query(query): Query<HubQuery>) -> laravel::Result<Page> {
    match tab(&query, &["audience", "campaigns"], "audience") {
        "campaigns" => marketing::campaigns_index(Authenticated(user)).await,
        _ => marketing::subscribers_index(Authenticated(user)).await,
    }
}

pub async fn search_seo(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<HubQuery>,
) -> laravel::Result<Page> {
    match tab(&query, &["search", "rewrites"], "search") {
        "rewrites" => marketing::rewrites_index(Authenticated(user)).await,
        _ => marketing::search_index(Authenticated(user)).await,
    }
}

pub async fn promotions(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<HubQuery>,
) -> laravel::Result<Page> {
    match tab(&query, &["coupons", "rules", "tier-prices"], "coupons") {
        "rules" => marketing::rules_index(Authenticated(user)).await,
        "tier-prices" => extensions::tiers_index(Authenticated(user)).await,
        _ => {
            coupons::index(
                Authenticated(user),
                Query(coupons::CouponFilters {
                    q: query.q,
                    status: query.status,
                    sort: query.sort,
                }),
            )
            .await
        }
    }
}

pub async fn customers_hub(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<HubQuery>,
) -> laravel::Result<Page> {
    match tab(&query, &["customers", "deletion-requests"], "customers") {
        "deletion-requests" => customer_groups::deletions_index(Authenticated(user)).await,
        _ => {
            customers::index(
                Authenticated(user),
                Query(customers::CustomerFilters {
                    q: query.q,
                    role: query.role,
                    sort: query.sort,
                }),
            )
            .await
        }
    }
}

pub async fn developers_hub(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<HubQuery>,
    sanctum: Inject<Sanctum>,
) -> laravel::Result<Page> {
    match tab(&query, &["tokens", "webhooks", "docs"], "tokens") {
        "webhooks" => developers::webhooks_index(Authenticated(user)).await,
        "docs" => developers::docs(Authenticated(user)).await,
        _ => developers::tokens_index(Authenticated(user), sanctum).await,
    }
}

// Old page URLs redirect to their hub tab, after the permission check
// the old page made.
macro_rules! hub_redirect {
    ($name:ident, $permission:expr, $target:expr) => {
        pub async fn $name(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
            ensure_permission(&user, $permission).await?;
            Ok(Redirect::to($target))
        }
    };
}

hub_redirect!(
    redirect_attributes,
    "catalog.manage",
    "/admin/catalog-structure?tab=attributes"
);
hub_redirect!(
    redirect_families,
    "catalog.manage",
    "/admin/catalog-structure?tab=families"
);
hub_redirect!(redirect_coupons, "marketing.manage", "/admin/promotions?tab=coupons");
hub_redirect!(redirect_rules, "marketing.manage", "/admin/promotions?tab=rules");
hub_redirect!(
    redirect_tier_prices,
    "extensions.manage",
    "/admin/promotions?tab=tier-prices"
);
hub_redirect!(redirect_channels, "settings.manage", "/admin/markets?tab=channels");
hub_redirect!(redirect_locales, "settings.manage", "/admin/markets?tab=locales");
hub_redirect!(redirect_currencies, "settings.manage", "/admin/markets?tab=currencies");
hub_redirect!(redirect_shipping_zones, "settings.manage", "/admin/shipping?tab=zones");
hub_redirect!(redirect_pages, "marketing.manage", "/admin/content?tab=pages");
hub_redirect!(redirect_blocks, "marketing.manage", "/admin/content?tab=blocks");
hub_redirect!(redirect_banners, "marketing.manage", "/admin/content?tab=banners");
hub_redirect!(redirect_themes, "settings.manage", "/admin/content?tab=themes");
hub_redirect!(redirect_subscribers, "marketing.manage", "/admin/email?tab=audience");
hub_redirect!(redirect_campaigns, "marketing.manage", "/admin/email?tab=campaigns");
hub_redirect!(redirect_search, "marketing.manage", "/admin/search-seo?tab=search");
hub_redirect!(redirect_rewrites, "marketing.manage", "/admin/search-seo?tab=rewrites");
hub_redirect!(
    redirect_deletion_requests,
    "customers.manage",
    "/admin/customers?tab=deletion-requests"
);
hub_redirect!(redirect_api_tokens, "ops.manage", "/admin/developers?tab=tokens");
hub_redirect!(redirect_webhooks, "ops.manage", "/admin/developers?tab=webhooks");
hub_redirect!(redirect_api_docs, "ops.manage", "/admin/developers?tab=docs");
hub_redirect!(redirect_bookings, "extensions.manage", "/admin/bookings");
hub_redirect!(redirect_subscriptions, "extensions.manage", "/admin/subscriptions");
hub_redirect!(redirect_gift_cards, "extensions.manage", "/admin/gift-cards");
hub_redirect!(redirect_loyalty, "extensions.manage", "/admin/loyalty");
hub_redirect!(redirect_companies, "extensions.manage", "/admin/companies");
hub_redirect!(redirect_quotes, "extensions.manage", "/admin/quotes");
hub_redirect!(redirect_marketplace, "extensions.manage", "/admin/marketplace/sellers");

/// The notifications page is gone; the dashboard attention queue is
/// the one inbox. Old links land there.
pub async fn redirect_notifications(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    ensure_admin_access(&user).await?;
    Ok(Redirect::to("/admin"))
}

// Small create/edit pages became drawer forms on their index; old
// create/edit URLs open the index with the drawer raised.
macro_rules! drawer_create_redirect {
    ($name:ident, $permission:expr, $target:expr) => {
        pub async fn $name(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
            ensure_permission(&user, $permission).await?;
            Ok(Redirect::to($target))
        }
    };
}

drawer_create_redirect!(redirect_brand_create, "catalog.manage", "/admin/brands?new=1");
drawer_create_redirect!(
    redirect_family_create,
    "catalog.manage",
    "/admin/catalog-structure?tab=families&new=1"
);
drawer_create_redirect!(
    redirect_channel_create,
    "settings.manage",
    "/admin/markets?tab=channels&new=1"
);
drawer_create_redirect!(
    redirect_locale_create,
    "settings.manage",
    "/admin/markets?tab=locales&new=1"
);
drawer_create_redirect!(
    redirect_currency_create,
    "settings.manage",
    "/admin/markets?tab=currencies&new=1"
);
drawer_create_redirect!(
    redirect_zone_create,
    "settings.manage",
    "/admin/shipping?tab=zones&new=1"
);
drawer_create_redirect!(redirect_tax_create, "settings.manage", "/admin/tax?new=1");
drawer_create_redirect!(redirect_payment_create, "settings.manage", "/admin/payments?new=1");
drawer_create_redirect!(
    redirect_group_create,
    "customers.manage",
    "/admin/customer-groups?new=1"
);

pub async fn redirect_brand_edit(Authenticated(user): Authenticated<User>, brand: Brand) -> laravel::Result<Redirect> {
    ensure_permission(&user, "catalog.manage").await?;
    Ok(Redirect::to(format!("/admin/brands?edit={}", brand.slug)))
}

pub async fn redirect_family_edit(
    Authenticated(user): Authenticated<User>,
    family: AttributeFamily,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "catalog.manage").await?;
    Ok(Redirect::to(format!(
        "/admin/catalog-structure?tab=families&edit={}",
        family.id
    )))
}

pub async fn redirect_channel_edit(
    Authenticated(user): Authenticated<User>,
    channel: Channel,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    Ok(Redirect::to(format!("/admin/markets?tab=channels&edit={}", channel.id)))
}

pub async fn redirect_locale_edit(
    Authenticated(user): Authenticated<User>,
    locale: StoreLocale,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    Ok(Redirect::to(format!("/admin/markets?tab=locales&edit={}", locale.id)))
}

pub async fn redirect_currency_edit(
    Authenticated(user): Authenticated<User>,
    currency: StoreCurrency,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    Ok(Redirect::to(format!(
        "/admin/markets?tab=currencies&edit={}",
        currency.id
    )))
}

pub async fn redirect_zone_edit(
    Authenticated(user): Authenticated<User>,
    zone: ShippingZone,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    Ok(Redirect::to(format!("/admin/shipping?tab=zones&edit={}", zone.id)))
}

pub async fn redirect_tax_edit(
    Authenticated(user): Authenticated<User>,
    tax_category: TaxCategory,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    Ok(Redirect::to(format!("/admin/tax?edit={}", tax_category.id)))
}

pub async fn redirect_payment_edit(
    Authenticated(user): Authenticated<User>,
    method: PaymentMethod,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "settings.manage").await?;
    Ok(Redirect::to(format!("/admin/payments?edit={}", method.id)))
}

pub async fn redirect_group_edit(
    Authenticated(user): Authenticated<User>,
    group: CustomerGroup,
) -> laravel::Result<Redirect> {
    ensure_permission(&user, "customers.manage").await?;
    Ok(Redirect::to(format!("/admin/customer-groups?edit={}", group.id)))
}
