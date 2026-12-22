use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::http::handlers::admin::ensure_permission;
use crate::models::{
    AttributeFamily, Banner, Brand, CatalogAttribute, Category, Channel, CmsBlock, CmsPage, Coupon, PaymentMethod,
    PriceRule, SearchSynonym, SearchTerm, ShippingMethod, ShippingZone, StoreCurrency, StoreLocale, TaxCategory,
    TaxRate, UrlRewrite, User,
};

#[laravel::input]
#[validate(authenticated)]
pub struct BulkAction {
    #[validate(required, one_of(["activate", "deactivate", "delete"]))]
    pub action: String,
    #[validate(bail, required, max_items(100))]
    pub ids: Vec<i64>,
}

/// Shared mass-action endpoint for simple admin resources (Slice 4).
/// Whitelist only: each resource keeps the permission its own
/// handlers require, and actions a resource does not support are
/// refused rather than guessed. Resources whose delete has guards
/// or side effects (categories with products, customer groups,
/// roles, orders...) are deliberately absent or toggle-only.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(resource): Params<String>,
    Valid(input): Valid<BulkAction>,
) -> laravel::Result<Redirect> {
    let permission = match resource.as_str() {
        "brands" | "categories" | "attributes" | "families" => "catalog.manage",
        "coupons" | "price-rules" | "cms-pages" | "cms-blocks" | "banners" | "url-rewrites" | "search-synonyms"
        | "search-terms" => "marketing.manage",
        "channels" | "locales" | "currencies" | "shipping-zones" | "shipping-methods" | "payment-methods"
        | "tax-rates" | "tax-categories" => "settings.manage",
        _ => laravel::abort!(404),
    };
    ensure_permission(&user, permission).await?;

    let ids = input.ids.clone();
    let active = match input.action.as_str() {
        "activate" => Some(true),
        "deactivate" => Some(false),
        _ => None,
    };

    macro_rules! toggle {
        ($model:ty) => {
            match active {
                Some(value) => {
                    <$model>::query()
                        .filter(<$model>::id.is_in(ids.clone()))
                        .update()
                        .is_active(value)
                        .await?;
                }
                None => laravel::abort!(422),
            }
        };
    }
    macro_rules! toggle_or_delete {
        ($model:ty) => {
            match active {
                Some(value) => {
                    <$model>::query()
                        .filter(<$model>::id.is_in(ids.clone()))
                        .update()
                        .is_active(value)
                        .await?;
                }
                None => {
                    <$model>::query()
                        .filter(<$model>::id.is_in(ids.clone()))
                        .delete()
                        .await?;
                }
            }
        };
    }
    // Default channel/locale/currency can be activated but never
    // deactivated in bulk; the store always needs one live default.
    macro_rules! toggle_guarded_default {
        ($model:ty) => {
            match active {
                Some(true) => {
                    <$model>::query()
                        .filter(<$model>::id.is_in(ids.clone()))
                        .update()
                        .is_active(true)
                        .await?;
                }
                Some(false) => {
                    <$model>::query()
                        .filter(<$model>::id.is_in(ids.clone()) & <$model>::is_default.eq(false))
                        .update()
                        .is_active(false)
                        .await?;
                }
                None => laravel::abort!(422),
            }
        };
    }

    match resource.as_str() {
        "brands" => toggle_or_delete!(Brand),
        "categories" => toggle!(Category),
        "attributes" => match active {
            None => {
                CatalogAttribute::query()
                    .filter(CatalogAttribute::id.is_in(ids.clone()))
                    .delete()
                    .await?;
            }
            Some(_) => laravel::abort!(422),
        },
        "families" => match active {
            None => {
                AttributeFamily::query()
                    .filter(AttributeFamily::id.is_in(ids.clone()))
                    .delete()
                    .await?;
            }
            Some(_) => laravel::abort!(422),
        },
        "coupons" => toggle_or_delete!(Coupon),
        "price-rules" => toggle_or_delete!(PriceRule),
        "cms-pages" => toggle_or_delete!(CmsPage),
        "cms-blocks" => toggle_or_delete!(CmsBlock),
        "banners" => toggle_or_delete!(Banner),
        "url-rewrites" => toggle_or_delete!(UrlRewrite),
        "search-synonyms" => toggle_or_delete!(SearchSynonym),
        "search-terms" => match active {
            None => {
                SearchTerm::query()
                    .filter(SearchTerm::id.is_in(ids.clone()))
                    .delete()
                    .await?;
            }
            Some(_) => laravel::abort!(422),
        },
        "channels" => toggle_guarded_default!(Channel),
        "locales" => toggle_guarded_default!(StoreLocale),
        "currencies" => toggle!(StoreCurrency),
        "shipping-zones" => toggle_or_delete!(ShippingZone),
        "shipping-methods" => toggle_or_delete!(ShippingMethod),
        "tax-rates" => toggle_or_delete!(TaxRate),
        "tax-categories" => match active {
            None => {
                TaxCategory::query()
                    .filter(TaxCategory::id.is_in(ids.clone()))
                    .delete()
                    .await?;
            }
            Some(_) => laravel::abort!(422),
        },
        "payment-methods" => match active {
            Some(value) => {
                PaymentMethod::query()
                    .filter(PaymentMethod::id.is_in(ids.clone()))
                    .update()
                    .is_enabled(value)
                    .await?;
            }
            None => laravel::abort!(422),
        },
        _ => laravel::abort!(404),
    }

    Ok(Redirect::back().with("status", "Selection updated."))
}
