//! Reservations: `sp_complete_reservation`, `sp_cancel_reservation`, and the overlap rule the original lacked.

mod common;

use app::models::{Reservation, ReservationStatus};
use app::services::Error;
use app::services::reservations::{self, NewReservation};
use laravel::testing::prelude::*;
use laravel::time::civil::{self, Date, Time};

fn day() -> Date {
    civil::date(2026, 6, 1)
}

fn at(hour: i8, minute: i8) -> Time {
    civil::time(hour, minute, 0, 0)
}

struct Shop {
    client: u64,
    barber: u64,
    other_barber: u64,
    cut: u64,
}

async fn shop() -> Shop {
    Shop {
        client: common::user("client@x.com").await.id,
        barber: common::employee("barber@x.com").await.id,
        other_barber: common::employee("other@x.com").await.id,
        cut: common::service("Cut", "15.00", 30).await.id,
    }
}

impl Shop {
    fn booking(&self, time: Time) -> NewReservation {
        NewReservation {
            date: day(),
            time,
            client_id: self.client,
            employee_id: self.barber,
            service_id: self.cut,
        }
    }
}

fn rule(error: &laravel::Error) -> &Error {
    error.downcast_ref::<Error>().expect("a business rule error")
}

async fn status_of(id: u64) -> ReservationStatus {
    Reservation::query()
        .filter(Reservation::id.eq(id))
        .first()
        .await
        .unwrap()
        .unwrap()
        .status
}

#[laravel::test]
async fn a_booked_reservation_starts_pending(_app: Application) {
    let shop = shop().await;

    let reservation = reservations::book(shop.booking(at(10, 0))).await.unwrap();

    assert_eq!(reservation.status, ReservationStatus::Pending);
    assert_eq!(reservation.employee_id, shop.barber);
}

#[laravel::test]
async fn the_same_employee_cannot_have_overlapping_reservations(_app: Application) {
    let shop = shop().await;
    reservations::book(shop.booking(at(10, 0))).await.unwrap(); // 10:00-10:30

    for (hour, minute) in [(10, 0), (10, 15), (9, 45)] {
        let error = reservations::book(shop.booking(at(hour, minute))).await.unwrap_err();
        assert!(matches!(rule(&error), Error::Overlap), "{hour}:{minute} overlaps");
    }
    // Back to back is fine.
    reservations::book(shop.booking(at(10, 30))).await.unwrap();
    reservations::book(shop.booking(at(9, 30))).await.unwrap();
}

#[laravel::test]
async fn another_employee_or_another_day_does_not_overlap(_app: Application) {
    let shop = shop().await;
    reservations::book(shop.booking(at(10, 0))).await.unwrap();

    let other = NewReservation {
        employee_id: shop.other_barber,
        ..shop.booking(at(10, 0))
    };
    reservations::book(other).await.unwrap();
    let next_day = NewReservation {
        date: civil::date(2026, 6, 2),
        ..shop.booking(at(10, 0))
    };
    reservations::book(next_day).await.unwrap();
}

#[laravel::test]
async fn a_cancelled_or_deleted_reservation_frees_the_slot_but_a_completed_one_does_not(_app: Application) {
    let shop = shop().await;
    let first = reservations::book(shop.booking(at(10, 0))).await.unwrap();
    reservations::cancel(first.id).await.unwrap();
    let second = reservations::book(shop.booking(at(10, 0))).await.unwrap();

    let id = second.id;
    laravel::db::query!("UPDATE reservations SET deleted_at = NOW() WHERE id = {id}")
        .update()
        .await
        .unwrap();
    let third = reservations::book(shop.booking(at(10, 0))).await.unwrap();

    reservations::complete(third.id).await.unwrap();
    let error = reservations::book(shop.booking(at(10, 0))).await.unwrap_err();
    assert!(matches!(rule(&error), Error::Overlap));
}

#[laravel::test]
async fn booking_an_unknown_service_is_not_found(_app: Application) {
    let shop = shop().await;
    let new = NewReservation {
        service_id: shop.cut + 9999,
        ..shop.booking(at(10, 0))
    };

    let error = reservations::book(new).await.unwrap_err();

    assert!(matches!(rule(&error), Error::NotFound("service")));
}

#[laravel::test]
async fn a_pending_reservation_can_be_completed_or_cancelled(_app: Application) {
    let shop = shop().await;
    let done = reservations::book(shop.booking(at(9, 0))).await.unwrap();
    let dropped = reservations::book(shop.booking(at(11, 0))).await.unwrap();

    assert_eq!(
        reservations::complete(done.id).await.unwrap().status,
        ReservationStatus::Completed
    );
    assert_eq!(
        reservations::cancel(dropped.id).await.unwrap().status,
        ReservationStatus::Cancelled
    );
    assert_eq!(status_of(done.id).await, ReservationStatus::Completed);
    assert_eq!(status_of(dropped.id).await, ReservationStatus::Cancelled);
}

#[laravel::test]
async fn completed_and_cancelled_reservations_are_final(_app: Application) {
    let shop = shop().await;
    let done = reservations::book(shop.booking(at(9, 0))).await.unwrap();
    let dropped = reservations::book(shop.booking(at(11, 0))).await.unwrap();
    reservations::complete(done.id).await.unwrap();
    reservations::cancel(dropped.id).await.unwrap();

    for error in [
        reservations::cancel(done.id).await.unwrap_err(),
        reservations::complete(done.id).await.unwrap_err(),
        reservations::complete(dropped.id).await.unwrap_err(),
        reservations::cancel(dropped.id).await.unwrap_err(),
    ] {
        assert!(matches!(rule(&error), Error::InvalidTransition { .. }));
    }
    assert_eq!(status_of(done.id).await, ReservationStatus::Completed);
    assert_eq!(status_of(dropped.id).await, ReservationStatus::Cancelled);
}

#[laravel::test]
async fn completing_or_cancelling_an_unknown_or_deleted_reservation_is_not_found(_app: Application) {
    let shop = shop().await;
    let reservation = reservations::book(shop.booking(at(9, 0))).await.unwrap();
    let id = reservation.id;
    laravel::db::query!("UPDATE reservations SET deleted_at = NOW() WHERE id = {id}")
        .update()
        .await
        .unwrap();

    for id in [id, id + 9999] {
        for error in [
            reservations::complete(id).await.unwrap_err(),
            reservations::cancel(id).await.unwrap_err(),
        ] {
            assert!(matches!(rule(&error), Error::NotFound("reservation")));
        }
    }
}

#[laravel::test]
async fn rescheduling_moves_a_pending_reservation_and_checks_overlaps_without_counting_itself(_app: Application) {
    let shop = shop().await;
    let mine = reservations::book(shop.booking(at(10, 0))).await.unwrap();
    reservations::book(shop.booking(at(12, 0))).await.unwrap();

    // Overlapping its own old slot is fine.
    let moved = reservations::reschedule(mine.id, day(), at(10, 15), shop.barber)
        .await
        .unwrap();
    assert_eq!(moved.time, at(10, 15));
    // Onto another reservation is not.
    let error = reservations::reschedule(mine.id, day(), at(12, 15), shop.barber)
        .await
        .unwrap_err();
    assert!(matches!(rule(&error), Error::Overlap));
    // Another employee's agenda is free.
    let handed = reservations::reschedule(mine.id, day(), at(12, 0), shop.other_barber)
        .await
        .unwrap();
    assert_eq!(handed.employee_id, shop.other_barber);
}

#[laravel::test]
async fn only_a_pending_reservation_can_be_rescheduled(_app: Application) {
    let shop = shop().await;
    let done = reservations::book(shop.booking(at(10, 0))).await.unwrap();
    reservations::complete(done.id).await.unwrap();

    let error = reservations::reschedule(done.id, day(), at(15, 0), shop.barber)
        .await
        .unwrap_err();

    assert!(matches!(rule(&error), Error::InvalidTransition { .. }));
}

#[laravel::test]
async fn booking_for_an_unknown_employee_is_not_found(_app: Application) {
    let shop = shop().await;
    let new = NewReservation {
        employee_id: shop.barber + 9999,
        ..shop.booking(at(10, 0))
    };

    let error = reservations::book(new).await.unwrap_err();

    assert!(matches!(rule(&error), Error::NotFound("employee")));
}

#[laravel::test]
async fn only_a_user_with_the_employee_role_can_be_booked(_app: Application) {
    let shop = shop().await;
    let client_only = common::user_with_role("not-staff@x.com", "client").await;
    let new = NewReservation {
        employee_id: client_only.id,
        ..shop.booking(at(10, 0))
    };

    let error = reservations::book(new).await.unwrap_err();

    assert!(matches!(rule(&error), Error::NotAnEmployee));
}

#[laravel::test]
async fn rescheduling_to_a_user_without_the_employee_role_is_refused(_app: Application) {
    let shop = shop().await;
    let booked = reservations::book(shop.booking(at(10, 0))).await.unwrap();
    let client_only = common::user_with_role("not-staff@x.com", "client").await;

    let error = reservations::reschedule(booked.id, day(), at(11, 0), client_only.id)
        .await
        .unwrap_err();

    assert!(matches!(rule(&error), Error::NotAnEmployee));
}
