//! Two bills of the same reservation at the same time, on two real connections (see `concurrency.rs` for why).
//!
//! Every other test runs inside one never-committed transaction on a single connection, where two "concurrent"
//! requests take turns and `SELECT ... FOR UPDATE` never blocks. This test commits its rows to a database of its own
//! (`barbershop_concurrency`, next to the test database), runs the bookings on separate pooled connections and removes
//! its rows when done.

use std::process::Command;

use app::services::Error;
use app::services::reservations::{self, NewReservation};
use app::services::sales;
use laravel::db;
use laravel::time::civil;

const DATABASE: &str = "barbershop_concurrency_billing";
const ROUNDS: u8 = 10;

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
async fn two_bills_of_the_same_reservation_never_both_win() {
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
            clean().await;
            db::query!(
                "INSERT INTO users (name, email, password, created_at, updated_at)
                 VALUES ('Barbero', 'barbero@billing.test', 'x', NOW(6), NOW(6)),
                        ('Cliente', 'cliente@billing.test', 'x', NOW(6), NOW(6))"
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
                 WHERE users.email = 'barbero@billing.test' AND roles.name = 'employee'"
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
            let barber = db::query!("SELECT id FROM users WHERE email = 'barbero@billing.test'")
                .scalar::<u64>()
                .await
                .unwrap()
                .unwrap();
            let client = db::query!("SELECT id FROM users WHERE email = 'cliente@billing.test'")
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
                let booked = reservations::book(NewReservation {
                    date: civil::date(2031, 1, 1 + i8::try_from(round).unwrap()),
                    time: civil::time(10, 0, 0, 0),
                    client_id: client,
                    employee_id: barber,
                    service_id: service,
                })
                .await
                .unwrap();
                // Odd rounds race over a completed, unbilled reservation; even rounds over a pending one.
                if round % 2 == 1 {
                    reservations::complete(booked.id).await.unwrap();
                }
                let (first, second) = tokio::join!(
                    sales::invoice_reservation(booked.id),
                    sales::invoice_reservation(booked.id)
                );
                let live_sales = db::query!(
                    "SELECT COUNT(*) FROM sales WHERE reservation_id = {booked.id} AND deleted_at IS NULL"
                )
                .scalar::<i64>()
                .await
                .unwrap()
                .unwrap();
                outcomes.push((first.map(|sale| sale.id), second.map(|sale| sale.id), live_sales));
            }

            clean().await;

            outcomes
        })
        .await;

    for (round, (first, second, live_sales)) in outcomes.iter().enumerate() {
        let won = usize::from(first.is_ok()) + usize::from(second.is_ok());
        assert_eq!(
            won, 1,
            "round {round}: exactly one bill wins, got {first:?} and {second:?}"
        );
        assert_eq!(*live_sales, 1, "round {round}: one live sale");
        let lost = first.as_ref().err().or(second.as_ref().err()).unwrap();
        assert!(
            matches!(lost.downcast_ref::<Error>(), Some(Error::AlreadyBilled)),
            "the loser is told it is billed: {lost:?}"
        );
    }
}

async fn clean() {
    db::query!("DELETE FROM sale_detail_services")
        .statement()
        .await
        .unwrap();
    db::query!("DELETE FROM sale_detail_products")
        .statement()
        .await
        .unwrap();
    db::query!("DELETE FROM sales").statement().await.unwrap();
    db::query!("DELETE FROM reservations").statement().await.unwrap();
    db::query!("DELETE FROM user_roles").statement().await.unwrap();
    db::query!("DELETE FROM roles").statement().await.unwrap();
    db::query!("DELETE FROM services").statement().await.unwrap();
    db::query!("DELETE FROM users").statement().await.unwrap();
}
