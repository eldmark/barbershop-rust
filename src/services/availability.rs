//! Which start times a client may pick: the opening hours, the booking window and what each barber already has.
//! The grid is computed here, on the server; the page only draws it.

use laravel::db;
use laravel::time::civil::Date;
use serde::Serialize;

use super::Error;
use crate::config::shop::Shop;
use crate::models::Service;

/// The opening hours, in minutes since midnight.
#[derive(Debug, Clone)]
pub struct Hours {
    open: u32,
    close: u32,
    step: u32,
    days: Vec<i8>,
    ahead: i64,
}

impl Default for Hours {
    /// Monday to Saturday, 09:00 to 19:00, a start every 30 minutes, 30 days ahead.
    fn default() -> Self {
        Self::new("09:00", "19:00", "1,2,3,4,5,6", 30, 30).expect("the default hours are valid")
    }
}

impl Hours {
    /// # Errors
    ///
    /// A message naming what is wrong: an unreadable time, a close before the open, a weekday outside 1 to 7 or a
    /// step of zero.
    pub fn new(open: &str, close: &str, days: &str, step: u32, ahead: u32) -> Result<Self, String> {
        let open = clock(open).ok_or_else(|| format!("SHOP_OPEN `{open}` is not HH:MM"))?;
        let close = clock(close).ok_or_else(|| format!("SHOP_CLOSE `{close}` is not HH:MM"))?;
        if close <= open {
            return Err("SHOP_CLOSE must be after SHOP_OPEN".to_owned());
        }
        if step == 0 {
            return Err("SHOP_SLOT_MINUTES must be positive".to_owned());
        }
        let days = days
            .split(',')
            .map(|day| match day.trim().parse::<i8>() {
                Ok(number @ 1..=7) => Ok(number),
                _ => Err(format!("SHOP_DAYS `{day}` is not a weekday from 1 to 7")),
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self {
            open,
            close,
            step,
            days,
            ahead: i64::from(ahead),
        })
    }

    /// The hours of the environment, or the default (with an error in the log) when they are invalid.
    pub fn from_config() -> Self {
        let config = laravel::config();
        let shop = config.section::<Shop>();
        let parsed = (|| {
            let step = shop
                .slot_minutes
                .trim()
                .parse()
                .map_err(|_| "SHOP_SLOT_MINUTES is not a number".to_owned())?;
            let ahead = shop
                .days_ahead
                .trim()
                .parse()
                .map_err(|_| "SHOP_DAYS_AHEAD is not a number".to_owned())?;
            Self::new(&shop.open, &shop.close, &shop.days, step, ahead)
        })();

        parsed.unwrap_or_else(|reason| {
            tracing::error!(%reason, "invalid opening hours, using the default");
            Self::default()
        })
    }

    pub fn is_open_on(&self, date: Date) -> bool {
        self.days.contains(&date.weekday().to_monday_one_offset())
    }

    /// An open day from `today` to `ahead` days later.
    pub fn bookable(&self, date: Date, today: Date) -> bool {
        let distance = i64::from((date - today).get_days());

        self.is_open_on(date) && (0..=self.ahead).contains(&distance)
    }

    /// The open weekdays (1 is Monday), for the page's date picker.
    pub fn days(&self) -> &[i8] {
        &self.days
    }

    /// The last day a client may book when today is `today`.
    pub fn last_day(&self, today: Date) -> Date {
        let mut day = today;
        for _ in 0..self.ahead {
            day = day.tomorrow().unwrap_or(day);
        }
        day
    }

    /// Whether `time` (`HH:MM`) is one of the starts the grid offers on an empty day.
    pub fn is_on_grid(&self, time: &str) -> bool {
        clock(time).is_some_and(|minute| {
            minute >= self.open && minute < self.close && (minute - self.open).is_multiple_of(self.step)
        })
    }

    /// The starts (`HH:MM`) at which a service of `minutes` fits that day: on the grid, no earlier than `earliest`
    /// (a minute of the day, for today), ending by closing time and sharing no minute with the `busy`
    /// `(start, end)` ranges. Back to back is free.
    pub fn slots(&self, date: Date, minutes: u32, busy: &[(u32, u32)], earliest: u32) -> Vec<String> {
        if !self.is_open_on(date) {
            return Vec::new();
        }

        (self.open..self.close)
            .step_by(self.step as usize)
            .filter(|&start| start >= earliest && start + minutes <= self.close)
            .filter(|&start| busy.iter().all(|&(from, to)| start + minutes <= from || start >= to))
            .map(|start| format!("{:02}:{:02}", start / 60, start % 60))
            .collect()
    }
}

/// `HH:MM` as minutes since midnight.
fn clock(text: &str) -> Option<u32> {
    let (hour, minute) = text.split_once(':')?;
    let (hour, minute): (u32, u32) = (hour.parse().ok()?, minute.parse().ok()?);
    (text.len() == 5 && hour < 24 && minute < 60).then_some(hour * 60 + minute)
}

/// A barber and the starts still free on the day.
#[derive(Debug, Serialize)]
pub struct BarberSlots {
    pub id: u64,
    pub name: String,
    pub slots: Vec<String>,
}

/// Today's date and the minute of the day in the shop's timezone (UTC if the configured one is unknown).
pub fn shop_now() -> (Date, u32) {
    let config = laravel::config();
    let zone = &config.section::<Shop>().timezone;
    let now = laravel::now();
    let local = now.in_tz(zone).unwrap_or(now);
    let time = local.time();

    (
        local.date(),
        u32::from(time.hour().unsigned_abs()) * 60 + u32::from(time.minute().unsigned_abs()),
    )
}

/// Users who hold the employee role and are active, by name.
pub async fn barbers() -> laravel::Result<Vec<(u64, String)>> {
    let rows = db::query!(
        "SELECT users.id AS id, users.name AS name FROM users
         JOIN user_roles ON user_roles.user_id = users.id
         JOIN roles ON roles.id = user_roles.role_id
         WHERE roles.name = 'employee' AND users.active = 1
         ORDER BY users.name, users.id"
    )
    .select()
    .await?;

    Ok(rows
        .iter()
        .map(|row| (row.try_get("id").unwrap(), row.try_get("name").unwrap()))
        .collect())
}

/// Fails with `NotFound("employee")` unless `employee_id` is a bookable barber.
pub async fn ensure_barber(employee_id: u64) -> laravel::Result<()> {
    if barbers().await?.iter().any(|(id, _)| *id == employee_id) {
        Ok(())
    } else {
        Err(Error::NotFound("employee").into())
    }
}

/// The free starts of every barber for `service` on `date`, empty when the day cannot be booked. The reservation
/// being moved (`ignoring`) does not count as taken.
pub async fn grid(
    hours: &Hours,
    service: &Service,
    date: Date,
    ignoring: Option<u64>,
) -> laravel::Result<Vec<BarberSlots>> {
    let (today, now) = shop_now();
    if !hours.bookable(date, today) {
        return Ok(Vec::new());
    }
    let earliest = if date == today { now } else { 0 };
    let ignoring = ignoring.unwrap_or(0);
    let taken = db::query!(
        "SELECT reservations.employee_id AS employee_id,
                CAST(TIME_TO_SEC(reservations.time) DIV 60 AS SIGNED) AS start,
                CAST(services.duration_minutes AS SIGNED) AS minutes
         FROM reservations JOIN services ON services.id = reservations.service_id
         WHERE reservations.date = {date} AND reservations.deleted_at IS NULL
           AND reservations.status <> 'cancelled' AND reservations.id <> {ignoring}"
    )
    .select()
    .await?
    .iter()
    .map(|row| {
        let (employee, start, minutes): (u64, i64, i64) = (
            row.try_get("employee_id").unwrap(),
            row.try_get("start").unwrap(),
            row.try_get("minutes").unwrap(),
        );
        (employee, (start as u32, (start + minutes) as u32))
    })
    .collect::<Vec<_>>();

    Ok(barbers()
        .await?
        .into_iter()
        .map(|(id, name)| {
            let busy: Vec<_> = taken
                .iter()
                .filter(|(employee, _)| *employee == id)
                .map(|(_, range)| *range)
                .collect();

            BarberSlots {
                id,
                name,
                slots: hours.slots(date, service.duration_minutes, &busy, earliest),
            }
        })
        .collect())
}
