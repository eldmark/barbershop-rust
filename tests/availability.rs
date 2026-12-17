//! The slot grid: which start times a service of a given length may take on a day, from the opening hours and
//! the minutes already taken.

use app::services::availability::Hours;
use laravel::time::civil::{self, Date};

fn hours() -> Hours {
    Hours::new("09:00", "12:00", "1,2,3,4,5,6", 30, 30).unwrap()
}

/// A Monday.
fn monday() -> Date {
    civil::date(2027, 3, 1)
}

#[test]
fn a_free_day_offers_every_step_until_the_service_still_fits_before_closing() {
    let slots = hours().slots(monday(), 30, &[], 0);

    assert_eq!(slots, ["09:00", "09:30", "10:00", "10:30", "11:00", "11:30"]);
}

#[test]
fn a_longer_service_stops_offering_starts_that_would_run_past_closing() {
    let slots = hours().slots(monday(), 60, &[], 0);

    assert_eq!(slots, ["09:00", "09:30", "10:00", "10:30", "11:00"]);
}

#[test]
fn a_service_longer_than_the_day_has_no_slots() {
    assert!(hours().slots(monday(), 240, &[], 0).is_empty());
}

#[test]
fn taken_minutes_remove_every_start_that_would_share_one() {
    // Busy 10:00-10:30: a 30 minute service cannot start at 10:00, a 60 minute one cannot start at 09:30 either.
    let busy = [(600, 630)];

    assert_eq!(
        hours().slots(monday(), 30, &busy, 0),
        ["09:00", "09:30", "10:30", "11:00", "11:30"]
    );
    assert_eq!(hours().slots(monday(), 60, &busy, 0), ["09:00", "10:30", "11:00"]);
}

#[test]
fn back_to_back_is_allowed() {
    let busy = [(540, 570)]; // 09:00-09:30

    assert_eq!(hours().slots(monday(), 30, &busy, 0)[0], "09:30");
}

#[test]
fn a_reservation_longer_than_a_step_blocks_all_the_steps_it_covers() {
    let busy = [(540, 660)]; // 09:00-11:00

    assert_eq!(hours().slots(monday(), 30, &busy, 0), ["11:00", "11:30"]);
}

#[test]
fn nothing_starts_before_the_earliest_minute() {
    // 10:05 today: the next start on the grid is 10:30.
    assert_eq!(hours().slots(monday(), 30, &[], 605), ["10:30", "11:00", "11:30"]);
}

#[test]
fn closed_days_are_closed_and_open_days_are_open() {
    let sunday = civil::date(2027, 3, 7);

    assert!(hours().is_open_on(monday()));
    assert!(!hours().is_open_on(sunday));
    assert!(hours().slots(sunday, 30, &[], 0).is_empty());
}

#[test]
fn only_today_and_the_next_days_ahead_can_be_booked() {
    let today = monday();

    assert!(hours().bookable(today, today));
    assert!(hours().bookable(civil::date(2027, 3, 31), today)); // 30 days ahead, a Wednesday
    assert!(!hours().bookable(civil::date(2027, 4, 1), today)); // 31 days ahead
    assert!(!hours().bookable(civil::date(2027, 2, 28), today)); // yesterday-ish
    assert!(!hours().bookable(civil::date(2027, 3, 7), today)); // a closed day
}

#[test]
fn a_start_is_on_the_grid_only_when_the_slots_list_it() {
    assert!(hours().is_on_grid("10:30"));
    assert!(!hours().is_on_grid("10:10"));
    assert!(!hours().is_on_grid("08:30"));
    assert!(!hours().is_on_grid("soon"));
}

#[test]
fn bad_configuration_is_refused() {
    assert!(Hours::new("19:00", "09:00", "1", 30, 30).is_err());
    assert!(Hours::new("09:00", "19:00", "1,8", 30, 30).is_err());
    assert!(Hours::new("9am", "19:00", "1", 30, 30).is_err());
    assert!(Hours::new("09:00", "19:00", "1", 0, 30).is_err());
}

#[test]
fn the_default_is_monday_to_saturday_nine_to_seven() {
    let hours = Hours::default();

    assert!(hours.is_open_on(monday()));
    assert!(!hours.is_open_on(civil::date(2027, 3, 7)));
    assert_eq!(
        hours.slots(monday(), 30, &[], 0).first().map(String::as_str),
        Some("09:00")
    );
    assert_eq!(
        hours.slots(monday(), 30, &[], 0).last().map(String::as_str),
        Some("18:30")
    );
}
