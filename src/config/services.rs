use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// The password of the demo users. Without it the demo data is not seeded. No `Debug` derive: it is plain text.
#[derive(Clone, Section)]
pub struct Demo {
    #[env("DEMO_PASSWORD")]
    pub password: Option<String>,
}
