//! Reservations: booking without overlaps and the pending, completed, cancelled state machine
//! (`sp_complete_reservation`, `sp_cancel_reservation`).

use laravel::db;
use laravel::model::{create, update};
use laravel::time::civil::{Date, Time};

use super::Error;
use crate::models::{Reservation, ReservationStatus, Service};

pub struct NewReservation {
    pub date: Date,
    pub time: Time,
    pub client_id: u64,
    pub employee_id: u64,
    pub service_id: u64,
}

/// Books a pending reservation.
///
/// # Errors
///
/// `NotFound` for an unknown service or employee; `NotAnEmployee` unless the employee holds the `employee` role; `Overlap` when the employee has another reservation that
/// shares part of the service's duration that day.
pub async fn book(new: NewReservation) -> laravel::Result<Reservation> {
    db::transaction(async |_| {
        let service = Service::query()
            .filter(Service::id.eq(new.service_id) & Service::active())
            .first()
            .await?
            .ok_or(Error::NotFound("service"))?;
        ensure_free(new.employee_id, new.date, new.time, service.duration_minutes, None).await?;

        create!(Reservation {
            date: new.date,
            time: new.time,
            client_id: new.client_id,
            employee_id: new.employee_id,
            service_id: new.service_id,
        })
        .await
    })
    .await
}

/// Pending to completed.
///
/// # Errors
///
/// `NotFound` for an unknown or deleted reservation; `InvalidTransition` unless it is pending.
pub async fn complete(id: u64) -> laravel::Result<Reservation> {
    transition(id, ReservationStatus::Completed).await
}

/// Pending to cancelled. A cancelled reservation frees its slot.
///
/// # Errors
///
/// `NotFound` for an unknown or deleted reservation; `InvalidTransition` unless it is pending.
pub async fn cancel(id: u64) -> laravel::Result<Reservation> {
    transition(id, ReservationStatus::Cancelled).await
}

/// Moves a pending reservation to another time and employee, with the same overlap rule as [`book`].
///
/// # Errors
///
/// `NotFound`, `InvalidTransition` unless the reservation is pending, `NotAnEmployee`, or `Overlap`.
pub async fn reschedule(id: u64, date: Date, time: Time, employee_id: u64) -> laravel::Result<Reservation> {
    db::transaction(async |_| {
        let mut reservation = pending(id, ReservationStatus::Pending).await?;
        let service = Service::query()
            .filter(Service::id.eq(reservation.service_id))
            .first()
            .await?
            .ok_or(Error::NotFound("service"))?;
        ensure_free(employee_id, date, time, service.duration_minutes, Some(id)).await?;

        update!(reservation {
            date,
            time,
            employee_id
        })
        .await?;

        Ok(reservation)
    })
    .await
}

/// Locks the reservation, checks that it is pending and moves it to `to`. Not pending is `InvalidTransition`.
async fn transition(id: u64, to: ReservationStatus) -> laravel::Result<Reservation> {
    db::transaction(async |_| {
        let mut reservation = pending(id, to).await?;
        update!(reservation { status: to }).await?;

        Ok(reservation)
    })
    .await
}

async fn pending(id: u64, to: ReservationStatus) -> laravel::Result<Reservation> {
    let reservation = Reservation::query()
        .filter(Reservation::id.eq(id) & Reservation::active())
        .lock_for_update()
        .first()
        .await?
        .ok_or(Error::NotFound("reservation"))?;
    if reservation.status != ReservationStatus::Pending {
        return Err(Error::InvalidTransition {
            from: reservation.status,
            to,
        }
        .into());
    }

    Ok(reservation)
}

/// Fails with `Overlap` when the employee has a live (not cancelled, not deleted) reservation that day whose
/// time span shares any minute with `[time, time + minutes)`. Locking the employee's row first makes two
/// concurrent bookings for the same employee take turns, so both cannot pass the check.
pub(crate) async fn ensure_free(
    employee_id: u64,
    date: Date,
    time: Time,
    minutes: u32,
    ignoring: Option<u64>,
) -> laravel::Result<()> {
    db::query!("SELECT id FROM users WHERE id = {employee_id} FOR UPDATE")
        .select_one()
        .await?
        .ok_or(Error::NotFound("employee"))?;
    let employee_role = db::query!(
        "SELECT COUNT(*) FROM user_roles JOIN roles ON roles.id = user_roles.role_id
         WHERE user_roles.user_id = {employee_id} AND roles.name = 'employee'"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);
    if employee_role == 0 {
        return Err(Error::NotAnEmployee.into());
    }

    let start = i64::from(time.hour()) * 3600 + i64::from(time.minute()) * 60;
    let end = start + i64::from(minutes) * 60;
    let ignoring = ignoring.unwrap_or(0);
    // A locking read: it sees what the booking that held the employee's lock just committed, which the
    // transaction's snapshot (taken by its first plain read) would not.
    let clashes = db::query!(
        "SELECT reservations.id FROM reservations
         JOIN services ON services.id = reservations.service_id
         WHERE reservations.employee_id = {employee_id} AND reservations.date = {date}
           AND reservations.deleted_at IS NULL AND reservations.status <> 'cancelled'
           AND reservations.id <> {ignoring}
           AND TIME_TO_SEC(reservations.time) < {end}
           AND TIME_TO_SEC(reservations.time) + services.duration_minutes * 60 > {start}
         FOR UPDATE OF reservations"
    )
    .select()
    .await?
    .len();

    if clashes > 0 {
        return Err(Error::Overlap.into());
    }

    Ok(())
}
