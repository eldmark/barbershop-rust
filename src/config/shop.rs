use laravel::config::Section;

/// Opening hours of the shop. `services::availability::Hours` parses and validates them; see `docs/portal.md`.
#[derive(Debug, Clone, Section)]
pub struct Shop {
    /// First start of the day, `HH:MM`.
    #[env("SHOP_OPEN", default = "09:00")]
    pub open: String,

    /// The shop closes then: a service must end by this time.
    #[env("SHOP_CLOSE", default = "19:00")]
    pub close: String,

    /// Open days as ISO weekday numbers, 1 is Monday and 7 is Sunday.
    #[env("SHOP_DAYS", default = "1,2,3,4,5,6")]
    pub days: String,

    /// Minutes between two offered starts.
    #[env("SHOP_SLOT_MINUTES", default = "30")]
    pub slot_minutes: String,

    /// How many days ahead a client may book, counting today.
    #[env("SHOP_DAYS_AHEAD", default = "30")]
    pub days_ahead: String,

    /// The shop's timezone: it decides what "today" and "now" are.
    #[env("SHOP_TIMEZONE", default = "America/Guatemala")]
    pub timezone: String,
}
