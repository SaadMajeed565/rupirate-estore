use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};
use rupirate_activitylog::ActivityLogServiceProvider;
use rupirate_captcha::CaptchaServiceProvider;
use rupirate_cashier::CashierServiceProvider;
use rupirate_feed::FeedServiceProvider;
use rupirate_image::og::OgImageServiceProvider;
use rupirate_medialibrary::MediaLibraryServiceProvider;
use rupirate_permission::PermissionServiceProvider;
use rupirate_response_cache::{ResponseCacheServiceProvider, cache_response};
use rupirate_sanctum::SanctumServiceProvider;
use rupirate_settings::SettingsServiceProvider;
use rupirate_site_search::SiteSearchServiceProvider;
use rupirate_sitemap::SitemapServiceProvider;
use rupirate_suspicious_login::SuspiciousLoginServiceProvider;

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers
                .add(ResponseCacheServiceProvider)
                .add(SitemapServiceProvider)
                .add(FeedServiceProvider)
                .add(ActivityLogServiceProvider)
                .add(SettingsServiceProvider)
                .add(PermissionServiceProvider)
                .add(SiteSearchServiceProvider)
                .add(OgImageServiceProvider)
                .add(SuspiciousLoginServiceProvider)
                .add(CaptchaServiceProvider)
                .add(MediaLibraryServiceProvider)
                .add(SanctumServiceProvider)
                .add(CashierServiceProvider);
        })
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware)
                    .append(cache_response);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
