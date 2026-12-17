use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

/// The god user of the test database, as `csgt:god --init` would have written it to `.env`.
pub const GOD_EMAIL: &str = "sl@barbershop.com.gt";
/// The password of every demo user in the test database (`DEMO_PASSWORD` in `.env` for a real one).
pub const DEMO_PASSWORD: &str = "demo-only-password-0123";
pub const GOD_PASSWORD: &str = "test-only-god-password-0123456789";

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("AUTH_LOCALE", "es"),
            ("AUTH_REGISTER", "true"),
            ("AUTH_LAYOUT", "layouts.portal"),
            ("AUTH_HOME", "/inicio"),
            ("CRUD_LOCALE", "es"),
            ("DEMO_PASSWORD", DEMO_PASSWORD),
            ("CSGT_GOD_ENABLED", "true"),
            ("CSGT_GOD_EMAIL", GOD_EMAIL),
            ("CSGT_GOD_PASSWORD", GOD_PASSWORD),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
        .seed_once(crate::seeders::database)
}
