use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{account, admin, auth, cart, checkout, home, pages, products, seo};

pub fn routes(route: &mut Router) {
    route.get("/", home::show);
    route.get("/products", products::index);
    route.get("/products/{product:slug}", products::show);
    route.get("/categories/{category:slug}", products::category);
    route.get("/about", pages::about);
    route.get("/contact", pages::contact);
    route.get("/shipping-returns", pages::shipping_returns);
    route.get("/cart", cart::index);
    route.post("/cart", cart::store);
    route.patch("/cart/{cart_item}", cart::update);
    route.delete("/cart/{cart_item}", cart::destroy);
    route.post("/cart/coupon", cart::apply_coupon);
    route.post("/cart/coupon/remove", cart::remove_coupon);
    route.get("/checkout", checkout::show);
    route.post("/checkout", checkout::store);
    route.get("/checkout/thanks", checkout::thanks);
    route.get("/checkout/cancel", checkout::cancel);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);
        route.get("/forgot-password", auth::show_forgot_password);
        route.post("/forgot-password", auth::forgot_password);
        route.get("/reset-password", auth::show_reset_password);
        route.post("/reset-password", auth::reset_password);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);
        route.get("/account", account::show);
        route.get("/account/orders", account::orders);
        route.get("/account/orders/{order}", account::show_order);
        route.get("/account/profile", account::profile);
        route.post("/account/profile", account::update_profile);
        route.post("/account/password", account::update_password);
        route.get("/account/addresses", account::addresses);

        route.get("/admin", admin::dashboard::index);
        route.get("/admin/products", admin::products::index);
        route.get("/admin/products/create", admin::products::create);
        route.post("/admin/products", admin::products::store);
        route.post("/admin/products/bulk", admin::products::bulk);
        route.get("/admin/products/{product:slug}/edit", admin::products::edit);
        route.post("/admin/products/{product:slug}", admin::products::update);
        route.delete("/admin/products/{product:slug}", admin::products::destroy);
        route.get("/admin/categories", admin::categories::index);
        route.get("/admin/categories/create", admin::categories::create);
        route.post("/admin/categories", admin::categories::store);
        route.get("/admin/categories/{category:slug}/edit", admin::categories::edit);
        route.post("/admin/categories/{category:slug}", admin::categories::update);
        route.delete("/admin/categories/{category:slug}", admin::categories::destroy);
        route.get("/admin/orders", admin::orders::index);
        route.get("/admin/orders/export", admin::orders::export);
        route.get("/admin/orders/{order}", admin::orders::show);
        route.post("/admin/orders/{order}", admin::orders::update);
        route.get("/admin/customers", admin::customers::index);
        route.get("/admin/customers/{user}", admin::customers::show);
        route.post("/admin/customers/{user}", admin::customers::update);
        route.get("/admin/coupons", admin::coupons::index);
        route.get("/admin/coupons/create", admin::coupons::create);
        route.post("/admin/coupons", admin::coupons::store);
        route.get("/admin/coupons/{coupon}/edit", admin::coupons::edit);
        route.post("/admin/coupons/{coupon}", admin::coupons::update);
        route.delete("/admin/coupons/{coupon}", admin::coupons::destroy);
        route.get("/admin/settings", admin::settings::index);
        route.post("/admin/settings", admin::settings::update);
    });

    route.get("/robots.txt", seo::robots);
    route.get("/feed/products", seo::feed);
    route.get("/og/products/{product:slug}", seo::product_og);

    route.fallback(async || laravel::abort(404));
}
