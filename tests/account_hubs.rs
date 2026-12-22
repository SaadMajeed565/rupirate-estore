use app::models::User;
use laravel::testing::prelude::*;

/// Group 1 account merges: the old single-purpose account pages are tabs
/// in Settings / Wallet & perks / Business / Saved, and every old GET
/// URL redirects to its hub tab. POST endpoints keep their old paths.
#[laravel::test]
async fn account_hubs_render_and_old_urls_redirect(app: Application) {
    let customer = User::factory().create().await.unwrap();

    for (hub, component) in [
        ("/account/settings", "Account/Settings"),
        ("/account/settings?tab=security", "Account/Settings"),
        ("/account/settings?tab=privacy", "Account/Settings"),
        ("/account/wallet", "Account/Wallet"),
        ("/account/wallet?tab=gift-cards", "Account/Wallet"),
        ("/account/wallet?tab=downloads", "Account/Wallet"),
        ("/account/business", "Account/Business"),
        ("/account/business?tab=quotes", "Account/Business"),
        ("/account/saved", "Account/Saved"),
        ("/account/saved?tab=compare", "Account/Saved"),
    ] {
        app.get(hub)
            .acting_as(&customer)
            .await
            .assert_ok()
            .assert_inertia()
            .component(component);
    }

    for (old, target) in [
        ("/account/profile", "/account/settings?tab=profile"),
        ("/account/security", "/account/settings?tab=security"),
        ("/account/privacy", "/account/settings?tab=privacy"),
        ("/account/wishlist", "/account/saved?tab=wishlist"),
        ("/account/downloads", "/account/wallet?tab=downloads"),
        ("/account/bookings", "/account/wallet?tab=bookings"),
        ("/account/subscriptions", "/account/wallet?tab=subscriptions"),
        ("/account/gift-cards", "/account/wallet?tab=gift-cards"),
        ("/account/loyalty", "/account/wallet?tab=loyalty"),
        ("/account/company", "/account/business?tab=team"),
        ("/account/quotes", "/account/business?tab=quotes"),
    ] {
        app.get(old).acting_as(&customer).await.assert_redirect_to(target);
    }

    // Signed-in compare lands on the Saved tab; guests keep /compare.
    app.get("/compare")
        .acting_as(&customer)
        .await
        .assert_redirect_to("/account/saved?tab=compare");
    app.get("/compare").await.assert_ok();

    // Unknown tabs fall back instead of erroring.
    app.get("/account/wallet?tab=nope")
        .acting_as(&customer)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Account/Wallet");
}
