use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            // Deterministic app name: CI has no .env, so the framework
            // default ("Laravel") would leak into page titles.
            ("APP_NAME", "Rupirate E-Store"),
            ("APP_URL", "http://localhost:8000"),
            // Test-only key so signed URLs (download proxy) work in tests.
            ("APP_KEY", "base64:dGVzdC1vbmx5LWtleS1mb3Itc2lnbmVkLXVybHMtMDA="),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("DB_CONNECTION", "sqlite"),
            ("DATABASE_URL", "sqlite:database/testing.sqlite?mode=rwc"),
            ("FEATURE_STORE", "memory"),
            ("HEALTH_CHECKS", "database,cache,queue"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SOCIALITE_ROUTES", "false"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
}
