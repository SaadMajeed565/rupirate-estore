use app::models::{Brand, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn make_user(role: &str) -> User {
    let user = User::factory().create().await.unwrap();
    User::query()
        .filter(User::id.eq(user.id))
        .update()
        .role(role.to_string())
        .await
        .unwrap();
    User::find(user.id).await.unwrap().unwrap()
}

/// Group 2 admin regroup: merged pages are tabs in one hub nav item,
/// served by their original handlers; old GET URLs redirect to the
/// tab after the same permission check the old page made.
#[laravel::test]
async fn admin_hubs_render_their_tabs(app: Application) {
    let admin = make_user("admin").await;

    for (hub, component) in [
        ("/admin/catalog-structure", "Admin/Attributes/Index"),
        ("/admin/catalog-structure?tab=families", "Admin/Families/Index"),
        ("/admin/shipping", "Admin/Shipping/Index"),
        ("/admin/shipping?tab=zones", "Admin/ShippingZones/Index"),
        ("/admin/markets", "Admin/Channels/Index"),
        ("/admin/markets?tab=locales", "Admin/Locales/Index"),
        ("/admin/markets?tab=currencies", "Admin/Currencies/Index"),
        ("/admin/content", "Admin/Marketing/Pages/Index"),
        ("/admin/content?tab=blocks", "Admin/Marketing/Blocks/Index"),
        ("/admin/content?tab=banners", "Admin/Marketing/Banners/Index"),
        ("/admin/content?tab=themes", "Admin/Themes/Index"),
        ("/admin/email", "Admin/Marketing/Subscribers/Index"),
        ("/admin/email?tab=campaigns", "Admin/Marketing/Campaigns/Index"),
        ("/admin/search-seo", "Admin/Marketing/Search/Index"),
        ("/admin/search-seo?tab=rewrites", "Admin/Marketing/Rewrites/Index"),
        ("/admin/promotions", "Admin/Coupons/Index"),
        ("/admin/promotions?tab=rules", "Admin/Marketing/Rules/Index"),
        ("/admin/promotions?tab=tier-prices", "Admin/Extensions/TierPrices"),
        ("/admin/customers", "Admin/Customers/Index"),
        ("/admin/customers?tab=deletion-requests", "Admin/DeletionRequests/Index"),
        ("/admin/developers", "Admin/Developers/Tokens"),
        ("/admin/developers?tab=webhooks", "Admin/Developers/Webhooks"),
        ("/admin/developers?tab=docs", "Admin/Developers/Docs"),
        // Extensions dissolved into merchant-job groups, clean URLs.
        ("/admin/bookings", "Admin/Extensions/Bookings"),
        ("/admin/subscriptions", "Admin/Extensions/Subscriptions"),
        ("/admin/gift-cards", "Admin/Extensions/GiftCards"),
        ("/admin/loyalty", "Admin/Extensions/Loyalty"),
        ("/admin/companies", "Admin/Extensions/Companies"),
        ("/admin/quotes", "Admin/Extensions/Quotes"),
        ("/admin/marketplace/sellers", "Admin/Extensions/Marketplace"),
    ] {
        app.get(hub)
            .acting_as(&admin)
            .await
            .assert_ok()
            .assert_inertia()
            .component(component);
    }
}

#[laravel::test]
async fn old_admin_urls_redirect_to_hub_tabs(app: Application) {
    let admin = make_user("admin").await;
    let customer = make_user("customer").await;

    for (old, target) in [
        ("/admin/attributes", "/admin/catalog-structure?tab=attributes"),
        ("/admin/families", "/admin/catalog-structure?tab=families"),
        ("/admin/shipping-zones", "/admin/shipping?tab=zones"),
        ("/admin/channels", "/admin/markets?tab=channels"),
        ("/admin/locales", "/admin/markets?tab=locales"),
        ("/admin/currencies", "/admin/markets?tab=currencies"),
        ("/admin/marketing/pages", "/admin/content?tab=pages"),
        ("/admin/marketing/blocks", "/admin/content?tab=blocks"),
        ("/admin/marketing/banners", "/admin/content?tab=banners"),
        ("/admin/themes", "/admin/content?tab=themes"),
        ("/admin/marketing/subscribers", "/admin/email?tab=audience"),
        ("/admin/marketing/campaigns", "/admin/email?tab=campaigns"),
        ("/admin/marketing/search", "/admin/search-seo?tab=search"),
        ("/admin/marketing/rewrites", "/admin/search-seo?tab=rewrites"),
        ("/admin/coupons", "/admin/promotions?tab=coupons"),
        ("/admin/marketing/rules", "/admin/promotions?tab=rules"),
        ("/admin/extensions/tier-prices", "/admin/promotions?tab=tier-prices"),
        ("/admin/deletion-requests", "/admin/customers?tab=deletion-requests"),
        ("/admin/api-tokens", "/admin/developers?tab=tokens"),
        ("/admin/webhooks", "/admin/developers?tab=webhooks"),
        ("/admin/api-docs", "/admin/developers?tab=docs"),
        ("/admin/extensions/bookings", "/admin/bookings"),
        ("/admin/extensions/subscriptions", "/admin/subscriptions"),
        ("/admin/extensions/gift-cards", "/admin/gift-cards"),
        ("/admin/extensions/loyalty", "/admin/loyalty"),
        ("/admin/extensions/companies", "/admin/companies"),
        ("/admin/extensions/quotes", "/admin/quotes"),
        ("/admin/extensions/marketplace", "/admin/marketplace/sellers"),
        // Notifications page deleted; dashboard queue covers it.
        ("/admin/notifications", "/admin"),
    ] {
        app.get(old).acting_as(&admin).await.assert_redirect_to(target);
        // Permissions preserved exactly: no redirect leak for others.
        app.get(old).acting_as(&customer).await.assert_forbidden();
    }
}

#[laravel::test]
async fn small_create_edit_urls_open_the_drawer(app: Application) {
    let admin = make_user("admin").await;
    let customer = make_user("customer").await;
    let brand = create!(Brand {
        name: "Drawer Brand".to_string(),
        slug: "drawer-brand".to_string(),
        description: None::<String>,
        is_active: true,
    })
    .await
    .unwrap();

    for (old, target) in [
        ("/admin/brands/create", "/admin/brands?new=1"),
        ("/admin/families/create", "/admin/catalog-structure?tab=families&new=1"),
        ("/admin/channels/create", "/admin/markets?tab=channels&new=1"),
        ("/admin/locales/create", "/admin/markets?tab=locales&new=1"),
        ("/admin/currencies/create", "/admin/markets?tab=currencies&new=1"),
        ("/admin/shipping-zones/create", "/admin/shipping?tab=zones&new=1"),
        ("/admin/tax/create", "/admin/tax?new=1"),
        ("/admin/payments/create", "/admin/payments?new=1"),
        ("/admin/customer-groups/create", "/admin/customer-groups?new=1"),
    ] {
        app.get(old).acting_as(&admin).await.assert_redirect_to(target);
        app.get(old).acting_as(&customer).await.assert_forbidden();
    }

    app.get(format!("/admin/brands/{}/edit", brand.slug))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/brands?edit=drawer-brand");
}
