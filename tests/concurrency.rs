//! Two bookings for the same barber at the same time, on two real connections.
//!
//! Every other test runs inside one never-committed transaction on a single connection, where two "concurrent"
//! requests take turns and `SELECT ... FOR UPDATE` never blocks. This test commits its rows to a database of its own
//! (`barbershop_concurrency`, next to the test database), runs the bookings on separate pooled connections and removes
//! its rows when done.

use std::process::Command;

use app::services::Error;
use app::services::reservations::{self, NewReservation};
use laravel::db;
use laravel::time::civil;

const DATABASE: &str = "barbershop_concurrency";
const ROUNDS: u8 = 12;

/// The test database's URL (`DATABASE_URL` or `.env.testing`) pointed at this test's own database.
fn url() -> String {
    let base = std::env::var("DATABASE_URL").ok().unwrap_or_else(|| {
        let env = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/.env.testing")).expect("DATABASE_URL");
        env.lines()
            .find_map(|line| line.strip_prefix("DATABASE_URL="))
            .expect("DATABASE_URL in .env.testing")
            .trim()
            .to_owned()
    });
    let (server, _) = base.rsplit_once('/').expect("a database url");

    format!("{server}/{DATABASE}")
}

fn migrate(url: &str) {
    let status = Command::new(env!("CARGO_BIN_EXE_barbershop"))
        .args(["migrate", "--force"])
        .env("DATABASE_URL", url)
        .output()
        .expect("the app binary runs");
    assert!(status.status.success(), "{}", String::from_utf8_lossy(&status.stderr));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_bookings_for_the_same_slot_never_both_win() {
    let url = url();
    migrate(&url);
    let app = app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("DATABASE_URL", url.as_str()),
            ("SESSION_DRIVER", "memory"),
            ("CACHE_STORE", "memory"),
            ("QUEUE_CONNECTION", "sync"),
            ("BCRYPT_ROUNDS", "4"),
            ("OTEL_SDK_DISABLED", "true"),
        ])
        .create();

    let outcomes = app
        .scope(async || {
            // Committed rows: a barber with the employee role, a client, a service.
            db::query!("DELETE FROM reservations").statement().await.unwrap();
            db::query!(
                "INSERT INTO users (name, email, password, created_at, updated_at)
                 VALUES ('Barbero', 'barbero@concurrency.test', 'x', NOW(6), NOW(6)),
                        ('Cliente', 'cliente@concurrency.test', 'x', NOW(6), NOW(6))"
            )
            .statement()
            .await
            .unwrap();
            db::query!(
                "INSERT INTO roles (name, description, created_at, updated_at) VALUES ('employee', 'Empleado', NOW(6), NOW(6))"
            )
            .statement()
            .await
            .unwrap();
            db::query!(
                "INSERT INTO user_roles (user_id, role_id, created_at, updated_at)
                 SELECT users.id, roles.id, NOW(6), NOW(6) FROM users, roles
                 WHERE users.email = 'barbero@concurrency.test' AND roles.name = 'employee'"
            )
            .statement()
            .await
            .unwrap();
            db::query!(
                "INSERT INTO services (name, price, duration_minutes, created_at, updated_at) VALUES ('Corte', 25, 30, NOW(6), NOW(6))"
            )
            .statement()
            .await
            .unwrap();
            let barber = db::query!("SELECT id FROM users WHERE email = 'barbero@concurrency.test'")
                .scalar::<u64>()
                .await
                .unwrap()
                .unwrap();
            let client = db::query!("SELECT id FROM users WHERE email = 'cliente@concurrency.test'")
                .scalar::<u64>()
                .await
                .unwrap()
                .unwrap();
            let service = db::query!("SELECT id FROM services WHERE name = 'Corte'")
                .scalar::<u64>()
                .await
                .unwrap()
                .unwrap();

            let mut outcomes = Vec::new();
            for round in 0..ROUNDS {
                // Same barber, same day, times that overlap each other.
                let booking = |minute: i8| NewReservation {
                    date: civil::date(2031, 1, 1 + i8::try_from(round).unwrap()),
                    time: civil::time(10, minute, 0, 0),
                    client_id: client,
                    employee_id: barber,
                    service_id: service,
                };
                let (first, second) = tokio::join!(reservations::book(booking(0)), reservations::book(booking(15)));
                outcomes.push((first.map(|booked| booked.id), second.map(|booked| booked.id)));
            }

            // Clean up before anything can fail an assertion.
            db::query!("DELETE FROM reservations").statement().await.unwrap();
            db::query!("DELETE FROM user_roles").statement().await.unwrap();
            db::query!("DELETE FROM roles").statement().await.unwrap();
            db::query!("DELETE FROM services").statement().await.unwrap();
            db::query!("DELETE FROM users").statement().await.unwrap();

            outcomes
        })
        .await;

    for (round, (first, second)) in outcomes.iter().enumerate() {
        let won = usize::from(first.is_ok()) + usize::from(second.is_ok());
        assert_eq!(
            won, 1,
            "round {round}: exactly one booking wins, got {first:?} and {second:?}"
        );
        let lost = first.as_ref().err().or(second.as_ref().err()).unwrap();
        assert!(
            matches!(lost.downcast_ref::<Error>(), Some(Error::Overlap)),
            "the loser overlaps: {lost:?}"
        );
    }
}
