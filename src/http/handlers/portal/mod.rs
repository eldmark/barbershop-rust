//! The public client portal. A client only ever reaches their own reservations: every lookup by id is scoped to
//! the logged-in user, so someone else's reservation answers 404, as if it did not exist.

pub mod cancellations;
pub mod home;
pub mod landing;
pub mod reschedules;
pub mod reservations;
pub mod slots;

use laravel::errors::Status;
use laravel::time::civil::{self, Date, Time};

use crate::models::{Reservation, Service, User};
use crate::services::{Error, availability};
use availability::Hours;

/// A request the shop's rules refuse; the booking page turns each into a message.
#[derive(Debug, thiserror::Error, Status)]
pub enum Refused {
    #[error("The shop is closed that day or the day is out of the booking window")]
    #[status(422)]
    Closed,

    #[error("That start is not one of the shop's slots")]
    #[status(422)]
    OffGrid,

    #[error("That time has already passed")]
    #[status(422)]
    Past,
}

/// Parses `HH:MM`.
fn parse_time(text: &str) -> Result<Time, Refused> {
    let (hour, minute) = text.split_once(':').ok_or(Refused::OffGrid)?;
    let (hour, minute): (i8, i8) = (
        hour.parse().map_err(|_| Refused::OffGrid)?,
        minute.parse().map_err(|_| Refused::OffGrid)?,
    );

    civil::Time::new(hour, minute, 0, 0).map_err(|_| Refused::OffGrid)
}

/// Checks the day and the start against the opening hours and the clock, and returns the start as a time.
fn ensure_slot(hours: &Hours, date: Date, time: &str) -> Result<Time, Refused> {
    let (today, now) = availability::shop_now();
    if !hours.bookable(date, today) {
        return Err(Refused::Closed);
    }
    let start = parse_time(time)?;
    if !hours.is_on_grid(time) {
        return Err(Refused::OffGrid);
    }
    if date == today && (u32::from(start.hour().unsigned_abs()) * 60 + u32::from(start.minute().unsigned_abs())) < now {
        return Err(Refused::Past);
    }

    Ok(start)
}

/// The reservation `id` if it is the client's, not deleted. Anything else is a 404.
async fn own(client: &User, id: u64) -> laravel::Result<Reservation> {
    Ok(Reservation::query()
        .filter(Reservation::id.eq(id) & Reservation::client_id.eq(client.id) & Reservation::active())
        .first()
        .await?
        .ok_or(Error::NotFound("reservation"))?)
}

async fn service(id: u64) -> laravel::Result<Service> {
    Ok(Service::query()
        .filter(Service::id.eq(id) & Service::active())
        .first()
        .await?
        .ok_or(Error::NotFound("service"))?)
}
