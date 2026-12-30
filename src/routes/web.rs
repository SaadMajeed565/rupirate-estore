use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::ValidateSignature;
use laravel::prelude::*;

use crate::http::handlers::{
    account, admin, auth, cart, checkout, customers, extensions, home, marketing, marketplace, pages, preferences,
    products, seo,
};

pub fn routes(route: &mut Router) {
    route.get("/", home::show);
    route.get("/products", products::index);
    route.get("/products/{product:slug}", products::show);
    route.get("/categories/{category:slug}", products::category);
    route.get("/about", pages::about);
    route.get("/contact", pages::contact);
    route.get("/shipping-returns", pages::shipping_returns);
    route.get("/pages/{slug}", marketing::cms_page);
    route.post("/newsletter/subscribe", marketing::subscribe);
    route.get("/newsletter/confirm/{token}", marketing::confirm);
    route.get("/newsletter/unsubscribe/{token}", marketing::unsubscribe);
    route.get("/newsletter/track/{token}/open", marketing::track_open);
    route.get("/newsletter/track/{token}/click", marketing::track_click);
    route.post("/preferences", preferences::update);
    route.post("/cookie-consent", customers::cookie_consent);
    route.get("/sellers/{slug}", marketplace::seller_show);
    route.get("/compare", customers::compare_index);
    route.post("/compare", customers::compare_store);
    route.delete("/compare/{compare_item}", customers::compare_destroy);
    route.post("/reviews/{product_review}/helpful", customers::review_helpful);
    route.get("/cart", cart::index);
    route.post("/cart", cart::store);
    route.patch("/cart/{cart_item}", cart::update);
    route.delete("/cart/{cart_item}", cart::destroy);
    route.post("/cart/coupon", cart::apply_coupon);
    route.post("/cart/coupon/remove", cart::remove_coupon);
    route.get("/checkout", checkout::show);
    route.get("/checkout/shipping-rates", checkout::shipping_rates);
    route.post("/checkout", checkout::store);
    route.post("/checkout/gift-card", checkout::apply_gift_card);
    route.post("/checkout/gift-card/remove", checkout::remove_gift_card);
    route.get("/checkout/thanks", checkout::thanks);
    route.get("/checkout/cancel", checkout::cancel);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);
        route.get("/forgot-password", auth::show_forgot_password);
        route.post("/forgot-password", auth::forgot_password);
        route.get("/reset-password", auth::show_forgot_password);
        route.get("/reset-password/{token}", auth::show_reset_password);
        route.post("/reset-password", auth::reset_password);
        route.get("/auth/{provider}/redirect", auth::social_redirect);
        route.get("/auth/{provider}/callback", auth::social_callback);
        route.get("/two-factor-challenge", auth::show_two_factor_challenge);
        route.post("/two-factor-challenge", auth::two_factor_challenge);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);
        route.get("/confirm-password", auth::show_confirm_password);
        route.post("/confirm-password", auth::confirm_password);
        route.get("/account", account::show);
        route.get("/account/orders", account::orders);
        route.get("/account/orders/{order}", account::show_order);
        route.get("/account/settings", account::settings);
        route.get("/account/wallet", account::wallet);
        route.get("/account/business", account::business);
        route.get("/account/saved", account::saved);
        // Old account pages redirect to their hub tab.
        route.get("/account/profile", account::redirect_profile);
        route.post("/account/profile", account::update_profile);
        route.post("/account/password", account::update_password);
        route.get("/account/wishlist", account::redirect_wishlist);
        route.post("/wishlist", customers::wishlist_store);
        route.delete("/wishlist/{wishlist_item}", customers::wishlist_destroy);
        route.post(
            "/wishlist/{wishlist_item}/move-to-cart",
            customers::wishlist_move_to_cart,
        );
        route.post("/products/{product:slug}/reviews", customers::review_store);
        route.get("/account/addresses", customers::addresses_index);
        route.post("/account/addresses", customers::addresses_store);
        route.post("/account/addresses/{address}", customers::addresses_update);
        route.delete("/account/addresses/{address}", customers::addresses_destroy);
        route.post("/account/addresses/{address}/default", customers::addresses_default);
        route.get("/account/privacy", account::redirect_privacy);
        route.get("/account/privacy/export", customers::privacy_export);
        route.post("/account/privacy/deletion-request", customers::privacy_deletion_request);
        route.get("/account/security", account::redirect_security);
        route.post("/account/security/two-factor", account::two_factor_begin);
        route.post("/account/security/two-factor/confirm", account::two_factor_confirm);
        route.post("/account/security/two-factor/disable", account::two_factor_disable);
        route.post(
            "/account/security/two-factor/recovery-codes",
            account::two_factor_regenerate,
        );
        route.get("/account/downloads", account::redirect_downloads);
        // Phase 6a account pages.
        route.get("/account/bookings", account::redirect_bookings);
        route.post("/account/bookings/{booking}/cancel", extensions::bookings_cancel);
        route.get("/account/subscriptions", account::redirect_subscriptions);
        route.post(
            "/account/subscriptions/{subscription}",
            extensions::subscriptions_update,
        );
        route.get("/account/gift-cards", account::redirect_gift_cards);
        route.post("/account/gift-cards/check", extensions::gift_cards_check);
        // Phase 6b account pages: loyalty, company, quotes.
        route.get("/account/loyalty", account::redirect_loyalty);
        route.get("/account/company", account::redirect_company);
        route.post("/account/company", extensions::company_store);
        route.post("/account/company/members", extensions::company_members_store);
        route.post(
            "/account/company/members/{company_member}",
            extensions::company_members_update,
        );
        route.post("/account/company/orders/{order}/approval", extensions::company_approval);
        // Phase 6c marketplace: seller application + dashboard.
        route.get("/seller/apply", marketplace::apply_index);
        route.post("/seller/apply", marketplace::apply_store);
        route.get("/seller", marketplace::dashboard);
        route.get("/seller/orders", marketplace::orders);
        route.get("/seller/products", marketplace::products);
        route.get("/seller/earnings", marketplace::earnings);
        route.get("/seller/profile", marketplace::profile);
        route.post("/seller/profile", marketplace::profile_update);
        route.post("/seller/products", marketplace::products_store);
        route.post("/seller/products/{product}", marketplace::products_update);
        route.delete("/seller/products/{product}", marketplace::products_destroy);
        route.post("/seller/orders/{order}/ship", marketplace::orders_ship);
        route.post("/seller/shipments/{shipment}", marketplace::shipments_update);
        route.post("/seller/payouts", marketplace::payouts_store);
        route.post("/seller/payouts/{seller_payout}/cancel", marketplace::payouts_cancel);
        route.post("/seller/notifications/read-all", marketplace::notifications_read_all);
        route.get("/account/quotes", account::redirect_quotes);
        route.post("/account/quotes", extensions::quotes_store);
        route.post("/account/quotes/{quote}/accept", extensions::quotes_accept);
        route.post("/account/quotes/{quote}/reject", extensions::quotes_reject);
        route
            .get("/account/downloads/{download_entitlement}/file", account::download_file)
            .middleware(ValidateSignature);
        route.get("/account/orders/{order}/invoices/{invoice}", account::show_invoice);
        route.get(
            "/account/orders/{order}/invoices/{invoice}/pdf",
            account::download_invoice,
        );
        route.post("/account/orders/{order}/returns", account::store_return);

        route.get("/admin", admin::dashboard::index);
        route.get("/admin/search", admin::search::index);
        route.post("/admin/bulk/{resource}", admin::bulk::store);
        route.get("/admin/products", admin::products::index);
        route.get("/admin/products/create", admin::products::create);
        route.post("/admin/products", admin::products::store);
        route.post("/admin/products/bulk", admin::products::bulk);
        route.get("/admin/products/bulk-export", admin::products::bulk_export);
        route.get("/admin/products/{product:slug}/edit", admin::products::edit);
        route.post("/admin/products/{product:slug}", admin::products::update);
        route.post(
            "/admin/products/{product:slug}/variants/generate",
            admin::products::generate_variants,
        );
        route.delete("/admin/products/{product:slug}", admin::products::destroy);
        route.get("/admin/categories", admin::categories::index);
        route.get("/admin/categories/create", admin::categories::create);
        route.post("/admin/categories", admin::categories::store);
        route.get("/admin/categories/{category:slug}/edit", admin::categories::edit);
        route.post("/admin/categories/{category:slug}", admin::categories::update);
        route.delete("/admin/categories/{category:slug}", admin::categories::destroy);
        route.get("/admin/catalog-structure", admin::hubs::catalog_structure);
        route.get("/admin/attributes", admin::hubs::redirect_attributes);
        route.get("/admin/attributes/create", admin::attributes::create);
        route.post("/admin/attributes", admin::attributes::store);
        route.get("/admin/attributes/{catalog_attribute}/edit", admin::attributes::edit);
        route.post("/admin/attributes/{catalog_attribute}", admin::attributes::update);
        route.delete("/admin/attributes/{catalog_attribute}", admin::attributes::destroy);
        route.get("/admin/families", admin::hubs::redirect_families);
        route.get("/admin/families/create", admin::hubs::redirect_family_create);
        route.post("/admin/families", admin::families::store);
        route.get(
            "/admin/families/{attribute_family}/edit",
            admin::hubs::redirect_family_edit,
        );
        route.post("/admin/families/{attribute_family}", admin::families::update);
        route.delete("/admin/families/{attribute_family}", admin::families::destroy);
        route.get("/admin/brands", admin::brands::index);
        route.get("/admin/brands/create", admin::hubs::redirect_brand_create);
        route.post("/admin/brands", admin::brands::store);
        route.get("/admin/brands/{brand:slug}/edit", admin::hubs::redirect_brand_edit);
        route.post("/admin/brands/{brand:slug}", admin::brands::update);
        route.delete("/admin/brands/{brand:slug}", admin::brands::destroy);
        route.get("/admin/orders", admin::orders::index);
        route.get("/admin/orders/export", admin::orders::export);
        route.get("/admin/orders/bulk-export", admin::orders::bulk_export);
        route.get("/admin/orders/{order}", admin::orders::show);
        route.post("/admin/orders/{order}", admin::orders::update);
        route.post("/admin/orders/{order}/invoices", admin::sales::store_invoice);
        route.get("/admin/orders/{order}/invoices/{invoice}", admin::sales::show_invoice);
        route.get(
            "/admin/orders/{order}/invoices/{invoice}/pdf",
            admin::sales::download_invoice,
        );
        route.post("/admin/orders/{order}/shipments", admin::sales::store_shipment);
        route.post(
            "/admin/orders/{order}/shipments/{shipment}",
            admin::sales::update_shipment,
        );
        route.post("/admin/orders/{order}/refunds", admin::sales::store_refund);
        route.post("/admin/orders/{order}/comments", admin::sales::store_comment);
        route.post(
            "/admin/orders/{order}/returns/{return_request}",
            admin::sales::update_return,
        );
        route.get("/admin/customer-groups", admin::customer_groups::index);
        route.get("/admin/customer-groups/create", admin::hubs::redirect_group_create);
        route.post("/admin/customer-groups", admin::customer_groups::store);
        route.get(
            "/admin/customer-groups/{customer_group}/edit",
            admin::hubs::redirect_group_edit,
        );
        route.post(
            "/admin/customer-groups/{customer_group}",
            admin::customer_groups::update,
        );
        route.delete(
            "/admin/customer-groups/{customer_group}",
            admin::customer_groups::destroy,
        );
        route.get("/admin/reviews", admin::customer_groups::reviews_index);
        route.post("/admin/reviews/bulk", admin::customer_groups::reviews_bulk);
        route.post(
            "/admin/reviews/{product_review}",
            admin::customer_groups::reviews_update,
        );
        route.delete(
            "/admin/reviews/{product_review}",
            admin::customer_groups::reviews_destroy,
        );
        route.get("/admin/deletion-requests", admin::hubs::redirect_deletion_requests);
        route.post(
            "/admin/deletion-requests/{account_deletion_request}",
            admin::customer_groups::deletions_update,
        );
        route.get("/admin/customers", admin::hubs::customers_hub);
        route.post("/admin/customers/bulk", admin::customers::bulk);
        route.get("/admin/customers/bulk-export", admin::customers::bulk_export);
        route.get("/admin/customers/{user}", admin::customers::show);
        route.post("/admin/customers/{user}", admin::customers::update);
        route.get("/admin/promotions", admin::hubs::promotions);
        route.get("/admin/coupons", admin::hubs::redirect_coupons);
        route.get("/admin/coupons/create", admin::coupons::create);
        route.post("/admin/coupons", admin::coupons::store);
        route.get("/admin/coupons/{coupon}/edit", admin::coupons::edit);
        route.post("/admin/coupons/{coupon}", admin::coupons::update);
        route.delete("/admin/coupons/{coupon}", admin::coupons::destroy);
        route.get("/admin/markets", admin::hubs::markets);
        route.get("/admin/channels", admin::hubs::redirect_channels);
        route.get("/admin/channels/create", admin::hubs::redirect_channel_create);
        route.post("/admin/channels", admin::platform::channels_store);
        route.get("/admin/channels/{channel}/edit", admin::hubs::redirect_channel_edit);
        route.post("/admin/channels/{channel}", admin::platform::channels_update);
        route.delete("/admin/channels/{channel}", admin::platform::channels_destroy);
        route.get("/admin/locales", admin::hubs::redirect_locales);
        route.get("/admin/locales/create", admin::hubs::redirect_locale_create);
        route.post("/admin/locales", admin::platform::locales_store);
        route.get("/admin/locales/{locale}/edit", admin::hubs::redirect_locale_edit);
        route.post("/admin/locales/{locale}", admin::platform::locales_update);
        route.delete("/admin/locales/{locale}", admin::platform::locales_destroy);
        route.get("/admin/currencies", admin::hubs::redirect_currencies);
        route.get("/admin/currencies/create", admin::hubs::redirect_currency_create);
        route.post("/admin/currencies", admin::platform::currencies_store);
        route.get("/admin/currencies/{currency}/edit", admin::hubs::redirect_currency_edit);
        route.post("/admin/currencies/{currency}", admin::platform::currencies_update);
        route.delete("/admin/currencies/{currency}", admin::platform::currencies_destroy);
        route.get("/admin/tax", admin::platform::tax_index);
        route.get("/admin/tax/create", admin::hubs::redirect_tax_create);
        route.post("/admin/tax", admin::platform::tax_store);
        route.get("/admin/tax/{tax_category}/edit", admin::hubs::redirect_tax_edit);
        route.post("/admin/tax/{tax_category}", admin::platform::tax_update);
        route.delete("/admin/tax/{tax_category}", admin::platform::tax_destroy);
        route.get("/admin/shipping-zones", admin::hubs::redirect_shipping_zones);
        route.get("/admin/shipping-zones/create", admin::hubs::redirect_zone_create);
        route.post("/admin/shipping-zones", admin::shipping::zones_store);
        route.get(
            "/admin/shipping-zones/{shipping_zone}/edit",
            admin::hubs::redirect_zone_edit,
        );
        route.post("/admin/shipping-zones/{shipping_zone}", admin::shipping::zones_update);
        route.delete("/admin/shipping-zones/{shipping_zone}", admin::shipping::zones_destroy);
        route.get("/admin/shipping", admin::hubs::shipping_hub);
        route.get("/admin/shipping/create", admin::shipping::methods_create);
        route.post("/admin/shipping", admin::shipping::methods_store);
        route.get("/admin/shipping/{shipping_method}/edit", admin::shipping::methods_edit);
        route.post("/admin/shipping/{shipping_method}", admin::shipping::methods_update);
        route.delete("/admin/shipping/{shipping_method}", admin::shipping::methods_destroy);
        route.get("/admin/payments", admin::payments::index);
        route.get("/admin/payments/create", admin::hubs::redirect_payment_create);
        route.post("/admin/payments", admin::payments::store);
        route.get(
            "/admin/payments/{payment_method}/edit",
            admin::hubs::redirect_payment_edit,
        );
        route.post("/admin/payments/{payment_method}", admin::payments::update);
        route.delete("/admin/payments/{payment_method}", admin::payments::destroy);
        route.get("/admin/inventory", admin::inventory::index);
        route.get("/admin/inventory/sources/create", admin::inventory::sources_create);
        route.post("/admin/inventory/sources", admin::inventory::sources_store);
        route.get(
            "/admin/inventory/sources/{inventory_source}/edit",
            admin::inventory::sources_edit,
        );
        route.post(
            "/admin/inventory/sources/{inventory_source}",
            admin::inventory::sources_update,
        );
        route.delete(
            "/admin/inventory/sources/{inventory_source}",
            admin::inventory::sources_destroy,
        );
        route.post("/admin/inventory/adjust", admin::inventory::adjust);
        route.post("/admin/inventory/transfer", admin::inventory::transfer);

        // Marketing (Phase 4b): price rules, CMS, newsletter, search, rewrites.
        route.get("/admin/marketing/rules", admin::hubs::redirect_rules);
        route.get("/admin/marketing/rules/create", admin::marketing::rules_create);
        route.post("/admin/marketing/rules", admin::marketing::rules_store);
        route.get("/admin/marketing/rules/{price_rule}/edit", admin::marketing::rules_edit);
        route.post("/admin/marketing/rules/{price_rule}", admin::marketing::rules_update);
        route.delete("/admin/marketing/rules/{price_rule}", admin::marketing::rules_destroy);
        route.get("/admin/content", admin::hubs::content);
        route.get("/admin/marketing/pages", admin::hubs::redirect_pages);
        route.get("/admin/marketing/pages/create", admin::marketing::pages_create);
        route.post("/admin/marketing/pages", admin::marketing::pages_store);
        route.get("/admin/marketing/pages/{cms_page}/edit", admin::marketing::pages_edit);
        route.post("/admin/marketing/pages/{cms_page}", admin::marketing::pages_update);
        route.delete("/admin/marketing/pages/{cms_page}", admin::marketing::pages_destroy);
        route.get("/admin/marketing/blocks", admin::hubs::redirect_blocks);
        route.get("/admin/marketing/blocks/create", admin::marketing::blocks_create);
        route.post("/admin/marketing/blocks", admin::marketing::blocks_store);
        route.get(
            "/admin/marketing/blocks/{cms_block}/edit",
            admin::marketing::blocks_edit,
        );
        route.post("/admin/marketing/blocks/{cms_block}", admin::marketing::blocks_update);
        route.delete("/admin/marketing/blocks/{cms_block}", admin::marketing::blocks_destroy);
        route.get("/admin/marketing/banners", admin::hubs::redirect_banners);
        route.get("/admin/marketing/banners/create", admin::marketing::banners_create);
        route.post("/admin/marketing/banners", admin::marketing::banners_store);
        route.get("/admin/marketing/banners/{banner}/edit", admin::marketing::banners_edit);
        route.post("/admin/marketing/banners/{banner}", admin::marketing::banners_update);
        route.delete("/admin/marketing/banners/{banner}", admin::marketing::banners_destroy);
        route.get("/admin/email", admin::hubs::email);
        route.get("/admin/marketing/subscribers", admin::hubs::redirect_subscribers);
        route.post("/admin/marketing/subscribers/bulk", admin::marketing::subscribers_bulk);
        route.get(
            "/admin/marketing/subscribers/bulk-export",
            admin::marketing::subscribers_bulk_export,
        );
        route.get(
            "/admin/marketing/subscribers/create",
            admin::marketing::subscribers_create,
        );
        route.post("/admin/marketing/subscribers", admin::marketing::subscribers_store);
        route.get(
            "/admin/marketing/subscribers/{newsletter_subscriber}/edit",
            admin::marketing::subscribers_edit,
        );
        route.post(
            "/admin/marketing/subscribers/{newsletter_subscriber}",
            admin::marketing::subscribers_update,
        );
        route.delete(
            "/admin/marketing/subscribers/{newsletter_subscriber}",
            admin::marketing::subscribers_destroy,
        );
        route.get("/admin/marketing/campaigns", admin::hubs::redirect_campaigns);
        route.get("/admin/marketing/campaigns/create", admin::marketing::campaigns_create);
        route.post("/admin/marketing/campaigns", admin::marketing::campaigns_store);
        route.get(
            "/admin/marketing/campaigns/{newsletter_campaign}/edit",
            admin::marketing::campaigns_edit,
        );
        route.post(
            "/admin/marketing/campaigns/{newsletter_campaign}",
            admin::marketing::campaigns_update,
        );
        route.delete(
            "/admin/marketing/campaigns/{newsletter_campaign}",
            admin::marketing::campaigns_destroy,
        );
        route.post(
            "/admin/marketing/campaigns/{newsletter_campaign}/send",
            admin::marketing::campaigns_send,
        );
        route.get("/admin/search-seo", admin::hubs::search_seo);
        route.get("/admin/marketing/search", admin::hubs::redirect_search);
        route.get("/admin/marketing/search/create", admin::marketing::synonyms_create);
        route.post("/admin/marketing/search", admin::marketing::synonyms_store);
        route.get(
            "/admin/marketing/search/{search_synonym}/edit",
            admin::marketing::synonyms_edit,
        );
        route.post(
            "/admin/marketing/search/{search_synonym}",
            admin::marketing::synonyms_update,
        );
        route.delete(
            "/admin/marketing/search/{search_synonym}",
            admin::marketing::synonyms_destroy,
        );
        route.get("/admin/marketing/rewrites", admin::hubs::redirect_rewrites);
        route.get("/admin/marketing/rewrites/create", admin::marketing::rewrites_create);
        route.post("/admin/marketing/rewrites", admin::marketing::rewrites_store);
        route.get(
            "/admin/marketing/rewrites/{url_rewrite}/edit",
            admin::marketing::rewrites_edit,
        );
        route.post(
            "/admin/marketing/rewrites/{url_rewrite}",
            admin::marketing::rewrites_update,
        );
        route.delete(
            "/admin/marketing/rewrites/{url_rewrite}",
            admin::marketing::rewrites_destroy,
        );
        // Developers (Phase 5a): API tokens, webhooks, API reference.
        route.get("/admin/developers", admin::hubs::developers_hub);
        route.get("/admin/api-tokens", admin::hubs::redirect_api_tokens);
        route.post("/admin/api-tokens", admin::developers::tokens_store);
        route.delete("/admin/api-tokens/{token_id}", admin::developers::tokens_destroy);
        route.get("/admin/webhooks", admin::hubs::redirect_webhooks);
        route.post("/admin/webhooks", admin::developers::webhooks_store);
        route.post("/admin/webhooks/{webhook_endpoint}", admin::developers::webhooks_update);
        route.delete(
            "/admin/webhooks/{webhook_endpoint}",
            admin::developers::webhooks_destroy,
        );
        route.post(
            "/admin/webhooks/{webhook_endpoint}/test",
            admin::developers::webhooks_test,
        );
        route.get("/admin/api-docs", admin::hubs::redirect_api_docs);
        // Operations (Phase 5b): import/export, reports, roles,
        // notifications, audit log, backup/health/pulse.
        route.get("/admin/import-export", admin::operations::import_export_index);
        route.get("/admin/import-export/export/{kind}", admin::operations::export_download);
        route.post("/admin/import-export/import", admin::operations::import_store);
        route.get("/admin/reports", admin::operations::reports_index);
        route.get("/admin/reports/{key}/export", admin::operations::report_export);
        route.get("/admin/roles", admin::operations::roles_index);
        route.post("/admin/roles", admin::operations::roles_store);
        route.post("/admin/roles/assign", admin::operations::roles_assign);
        route.post("/admin/roles/{name}", admin::operations::roles_update);
        route.delete("/admin/roles/{name}", admin::operations::roles_destroy);
        route.get("/admin/notifications", admin::hubs::redirect_notifications);
        route.post(
            "/admin/notifications/read-all",
            admin::operations::notifications_read_all,
        );
        route.post("/admin/notifications/{id}/read", admin::operations::notifications_read);
        route.get("/admin/audit-log", admin::operations::audit_index);
        route.get("/admin/ops", admin::operations::ops_index);
        route.post("/admin/ops/backups", admin::operations::backup_run);
        route.get("/admin/ops/backups/{name}/download", admin::operations::backup_download);
        route.delete("/admin/ops/backups/{name}", admin::operations::backup_delete);
        route.post("/admin/ops/backup-schedule", admin::operations::backup_schedule_update);
        // Phase 6a extensions admin.
        route.get("/admin/bookings", admin::extensions::bookings_index);
        route.get("/admin/extensions/bookings", admin::hubs::redirect_bookings);
        route.post("/admin/extensions/schedules", admin::extensions::schedules_store);
        route.delete(
            "/admin/extensions/schedules/{booking_schedule}",
            admin::extensions::schedules_destroy,
        );
        route.post("/admin/extensions/blackouts", admin::extensions::blackouts_store);
        route.delete(
            "/admin/extensions/blackouts/{booking_blackout}",
            admin::extensions::blackouts_destroy,
        );
        route.post(
            "/admin/extensions/bookings/{booking}",
            admin::extensions::bookings_update,
        );
        route.get("/admin/subscriptions", admin::extensions::subscriptions_index);
        route.get("/admin/extensions/subscriptions", admin::hubs::redirect_subscriptions);
        route.post("/admin/extensions/plans", admin::extensions::plans_store);
        route.delete(
            "/admin/extensions/plans/{subscription_plan}",
            admin::extensions::plans_destroy,
        );
        route.post(
            "/admin/extensions/subscriptions/{subscription}",
            admin::extensions::subscriptions_update,
        );
        route.get("/admin/gift-cards", admin::extensions::gift_cards_index);
        route.get("/admin/extensions/gift-cards", admin::hubs::redirect_gift_cards);
        route.post("/admin/extensions/gift-cards", admin::extensions::gift_cards_store);
        route.post(
            "/admin/extensions/gift-cards/{gift_card}",
            admin::extensions::gift_cards_update,
        );
        // Phase 6b extensions admin: loyalty, companies, quotes, tiers.
        route.get("/admin/loyalty", admin::extensions::loyalty_index);
        route.get("/admin/extensions/loyalty", admin::hubs::redirect_loyalty);
        route.post(
            "/admin/extensions/loyalty/settings",
            admin::extensions::loyalty_settings_update,
        );
        route.post("/admin/extensions/loyalty/adjust", admin::extensions::loyalty_adjust);
        route.post(
            "/admin/extensions/loyalty/groups/{customer_group}",
            admin::extensions::loyalty_group_update,
        );
        route.get("/admin/companies", admin::extensions::companies_index);
        route.get("/admin/companies/{company}", admin::extensions::companies_show);
        route.get("/admin/extensions/companies", admin::hubs::redirect_companies);
        route.post("/admin/extensions/companies", admin::extensions::companies_store);
        route.post(
            "/admin/extensions/companies/{company}",
            admin::extensions::companies_update,
        );
        route.post(
            "/admin/extensions/companies/{company}/members",
            admin::extensions::company_members_store,
        );
        route.post(
            "/admin/extensions/company-members/{company_member}",
            admin::extensions::company_members_update,
        );
        route.get("/admin/quotes", admin::extensions::quotes_index);
        route.get("/admin/extensions/quotes", admin::hubs::redirect_quotes);
        route.post("/admin/extensions/quotes/{quote}", admin::extensions::quotes_respond);
        route.get("/admin/extensions/tier-prices", admin::hubs::redirect_tier_prices);
        route.post("/admin/extensions/tier-prices", admin::extensions::tiers_store);
        route.delete(
            "/admin/extensions/tier-prices/{tier_price}",
            admin::extensions::tiers_destroy,
        );
        // Phase 6c marketplace admin.
        route.get("/admin/marketplace", admin::marketplace::index);
        route.get("/admin/marketplace/sellers", admin::marketplace::sellers);
        route.get("/admin/marketplace/approvals", admin::marketplace::approvals);
        route.get("/admin/marketplace/payouts", admin::marketplace::payouts);
        route.get("/admin/marketplace/settings", admin::marketplace::settings);
        route.get("/admin/extensions/marketplace", admin::hubs::redirect_marketplace);
        route.post(
            "/admin/extensions/marketplace/settings",
            admin::marketplace::settings_update,
        );
        route.post(
            "/admin/extensions/marketplace/sellers/{seller}",
            admin::marketplace::sellers_update,
        );
        route.post(
            "/admin/extensions/marketplace/products/{product}",
            admin::marketplace::products_update,
        );
        route.post(
            "/admin/extensions/marketplace/category-commissions",
            admin::marketplace::category_commissions_store,
        );
        route.post(
            "/admin/extensions/marketplace/payouts/{seller_payout}",
            admin::marketplace::payouts_update,
        );
        route.get("/admin/themes", admin::hubs::redirect_themes);
        route.post("/admin/themes", admin::themes::update);
        route.post("/admin/themes/preview", admin::themes::preview);
        route.get("/admin/settings", admin::settings::index);
        route.post("/admin/settings", admin::settings::update);
    });

    route.get("/robots.txt", seo::robots);
    route.get("/feed/products", seo::feed);
    route.get("/og/products/{product:slug}", seo::product_og);

    route.fallback(async || laravel::abort(404));
}
