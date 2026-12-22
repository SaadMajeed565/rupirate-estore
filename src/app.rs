use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};
use rupirate::activitylog::ActivityLogServiceProvider;
use rupirate::analytics::AnalyticsServiceProvider;
use rupirate::backup::BackupServiceProvider;
use rupirate::captcha::CaptchaServiceProvider;
use rupirate::cashier::CashierServiceProvider;
use rupirate::excel::ExcelServiceProvider;
use rupirate::feed::FeedServiceProvider;
use rupirate::fortify::FortifyServiceProvider;
use rupirate::health::HealthServiceProvider;
use rupirate::image::og::OgImageServiceProvider;
use rupirate::localization::LocalizationServiceProvider;
use rupirate::medialibrary::MediaLibraryServiceProvider;
use rupirate::money::MoneyServiceProvider;
use rupirate::pdf::PdfServiceProvider;
use rupirate::permission::PermissionServiceProvider;
use rupirate::pulse::{PulseServiceProvider, record_pulse};
use rupirate::response_cache::{ResponseCacheServiceProvider, cache_response};
use rupirate::sanctum::{SanctumGuard, SanctumServiceProvider};
use rupirate::settings::SettingsServiceProvider;
use rupirate::site_search::SiteSearchServiceProvider;
use rupirate::sitemap::SitemapServiceProvider;
use rupirate::socialite::SocialiteServiceProvider;
use rupirate::suspicious_login::SuspiciousLoginServiceProvider;
use rupirate::webhook::WebhookServiceProvider;

use crate::http::middleware::{
    HandleInertiaRequests, apply_url_rewrites, example_middleware, fill_sitemap, private_no_cache,
};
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
                .add(CashierServiceProvider)
                .add(LocalizationServiceProvider)
                .add(MoneyServiceProvider)
                .add(PdfServiceProvider)
                .add(SocialiteServiceProvider)
                .add(FortifyServiceProvider)
                .add(WebhookServiceProvider)
                .add(ExcelServiceProvider)
                .add(AnalyticsServiceProvider)
                .add(BackupServiceProvider)
                .add(HealthServiceProvider)
                .add(PulseServiceProvider);
        })
        .with_services(|services| {
            // Bearer-token guard for the REST API (rupirate-sanctum).
            services.singleton(|_| async move { Ok(SanctumGuard::<User>::new()) });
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
                // cache_response must be outermost (first appended):
                // appended after the Inertia middleware it stored empty
                // bodies and served blank pages on hits. Private surfaces
                // veto writes from inside via DoNotCache.
                web.append(cache_response)
                    .append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware)
                    .append(fill_sitemap)
                    .append(apply_url_rewrites)
                    .append(private_no_cache)
                    .append(record_pulse);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
