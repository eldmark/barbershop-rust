//! The public client portal: home, the three-step booking, "my reservations", and the rule that a client only
//! ever sees and touches their own reservations.

mod common;

use app::models::{Reservation, ReservationStatus, Service, User};
use app::roles;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil::{self, Date};
use serde_json::json;

const CLIENT: &str = "client@example.com";
const OTHER_CLIENT: &str = "bob@example.com";
const BARBER: &str = "employee@example.com";

async fn user(email: &str) -> User {
    User::query()
        .filter(User::email.eq(email))
        .first()
        .await
        .unwrap()
        .expect("a demo user")
}

/// The first date at least `days` ahead that falls on the ISO weekday (1 is Monday), inside the booking window.
fn upcoming(weekday: i8, days: i32) -> Date {
    let mut date = laravel::time::today();
    for _ in 0..days {
        date = date.tomorrow().unwrap();
    }
    while date.weekday().to_monday_one_offset() != weekday {
        date = date.tomorrow().unwrap();
    }
    date
}

async fn cut() -> Service {
    common::service("Corte portal", "15.00", 30).await
}

async fn book(client: &User, barber: &User, service: &Service, date: Date, time: &str) -> Reservation {
    create!(Reservation {
        date,
        time: time
            .parse::<civil::Time>()
            .unwrap_or_else(|_| format!("{time}:00").parse().unwrap()),
        client_id: client.id,
        employee_id: barber.id,
        service_id: service.id,
    })
    .await
    .unwrap()
}

async fn status_of(reservation: &Reservation) -> ReservationStatus {
    Reservation::query()
        .filter(Reservation::id.eq(reservation.id))
        .first()
        .await
        .unwrap()
        .unwrap()
        .status
}

fn request(service: &Service, barber: &User, date: Date, time: &str) -> serde_json::Value {
    json!({ "service_id": service.id, "employee_id": barber.id, "date": date.to_string(), "time": time })
}

// Public pages and guards

#[laravel::test]
async fn the_home_is_public_has_no_sidebar_and_lists_the_services_board(app: Application) {
    let service = common::service("Afeitado {{ 1+1 }}", "35.00", 45).await;

    let page = app.get("/").await.assert_ok().text();

    assert!(page.contains("Corte, barba") && page.contains("para vos."));
    assert!(page.contains("Reservar"));
    assert!(page.contains("45 min"));
    assert!(page.contains("Q 35.00"));
    common::service("Peinado de gala", "1234.50", 30).await;
    let page = app.get("/").await.assert_ok().text();
    assert!(page.contains("Q 1,234.50"));
    assert!(page.contains("Afeitado"), "{page}");
    assert!(
        !page.contains("csgt-layout"),
        "the portal has its own layout, without the sidebar"
    );
    assert!(
        !page.contains("{{"),
        "a service name must not reach Vue as an interpolation"
    );
    let _ = service;
}

#[laravel::test]
async fn guests_are_sent_to_the_login_screen_for_the_private_pages(app: Application) {
    app.get("/reservar").await.assert_redirect_to("/login");
    app.get("/mis-reservas").await.assert_redirect_to("/login");
    app.get("/reservar/horarios").await.assert_redirect_to("/login");
    app.post("/reservar").json(json!({})).await.assert_unauthorized();
}

#[laravel::test]
async fn the_auth_screens_use_the_portal_layout(app: Application) {
    for path in ["/login", "/register"] {
        let page = app.get(path).await.assert_ok().text();
        assert!(page.contains("data-portal"), "{path} wears the portal layout");
        assert!(!page.contains("csgt-layout"));
    }
}

#[laravel::test]
async fn staff_cannot_use_the_portal(app: Application) {
    let barber = user(BARBER).await;

    app.get("/reservar").acting_as(&barber).await.assert_status(401);
    app.get("/mis-reservas").acting_as(&barber).await.assert_status(401);
}

#[laravel::test]
async fn registration_gives_the_client_role_and_the_portal_is_where_they_land(app: Application) {
    app.post("/register")
        .form([
            ("name", "Nuevo Cliente"),
            ("email", "nuevo@example.com"),
            ("password", "una-clave-larga-0123"),
            ("password_confirmation", "una-clave-larga-0123"),
        ])
        .await
        .assert_redirect_to("/inicio");
    let created = user("nuevo@example.com").await;

    app.get("/inicio")
        .acting_as(&created)
        .await
        .assert_redirect_to("/mis-reservas");
    app.get("/mis-reservas").acting_as(&created).await.assert_ok();
    let role = roles::CLIENT;
    let has_role = laravel::db::query!(
        "SELECT COUNT(*) FROM user_roles JOIN roles ON roles.id = user_roles.role_id
         WHERE user_roles.user_id = {created.id} AND roles.name = {role}"
    )
    .scalar::<i64>()
    .await
    .unwrap();
    assert_eq!(has_role, Some(1));
}

#[laravel::test]
async fn staff_logging_in_land_on_the_panel(app: Application) {
    let barber = user(BARBER).await;

    app.get("/inicio").acting_as(&barber).await.assert_redirect_to("/home");
}

// Slots

#[laravel::test]
async fn the_slot_grid_lists_each_barber_with_the_free_starts_of_the_day(app: Application) {
    let client = user(CLIENT).await;
    let service = cut().await;
    let day = upcoming(2, 3);

    let response = app
        .get(format!("/reservar/horarios?service={}&date={day}", service.id))
        .acting_as(&client)
        .await;
    response.assert_ok();

    response.assert_json_count_at("employees", 3);
    response.assert_json_path("open", true);
    response.assert_json_path("employees.0.slots.0", "09:00");
    response.assert_json_path_where("employees.0.slots", |slots: Vec<String>| {
        slots.last().map(String::as_str) == Some("18:30") && slots.len() == 20
    });
}

#[laravel::test]
async fn a_booked_start_disappears_only_for_that_barber(app: Application) {
    let (client, barber) = (user(CLIENT).await, user(BARBER).await);
    let service = cut().await;
    let day = upcoming(2, 3);
    book(&user(OTHER_CLIENT).await, &barber, &service, day, "10:00").await;

    let response = app
        .get(format!("/reservar/horarios?service={}&date={day}", service.id))
        .acting_as(&client)
        .await;
    response.assert_ok();

    let employees = response.json();
    for employee in employees["employees"].as_array().unwrap() {
        let slots: Vec<&str> = employee["slots"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s.as_str().unwrap())
            .collect();
        if employee["id"] == json!(barber.id) {
            assert!(!slots.contains(&"10:00") && slots.contains(&"09:30") && slots.contains(&"10:30"));
        } else {
            assert!(slots.contains(&"10:00"));
        }
    }
}

#[laravel::test]
async fn a_cancelled_reservation_frees_its_slot(app: Application) {
    let (client, barber) = (user(CLIENT).await, user(BARBER).await);
    let service = cut().await;
    let day = upcoming(2, 3);
    let taken = book(&user(OTHER_CLIENT).await, &barber, &service, day, "10:00").await;
    app::services::reservations::cancel(taken.id).await.unwrap();

    let response = app
        .get(format!("/reservar/horarios?service={}&date={day}", service.id))
        .acting_as(&client)
        .await;

    let body = response.json();
    let mine = body["employees"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["id"] == json!(barber.id))
        .unwrap();
    assert!(mine["slots"].as_array().unwrap().contains(&json!("10:00")));
}

#[laravel::test]
async fn a_closed_day_or_a_day_out_of_the_window_has_no_slots(app: Application) {
    let client = user(CLIENT).await;
    let service = cut().await;

    for day in [upcoming(7, 3), upcoming(2, 45), civil::date(2020, 1, 7)] {
        let response = app
            .get(format!("/reservar/horarios?service={}&date={day}", service.id))
            .acting_as(&client)
            .await;
        response.assert_ok();
        response.assert_json_path("open", false);
        response.assert_json_count_at("employees", 0);
    }
}

#[laravel::test]
async fn an_unknown_service_has_no_slots(app: Application) {
    let client = user(CLIENT).await;

    app.get(format!("/reservar/horarios?service=999999&date={}", upcoming(2, 3)))
        .acting_as(&client)
        .await
        .assert_status(404);
}

// Booking

#[laravel::test]
async fn the_booking_page_carries_the_services_as_json_props(app: Application) {
    let client = user(CLIENT).await;
    cut().await;

    let page = app.get("/reservar").acting_as(&client).await.assert_ok().text();

    assert!(page.contains("<portal-booking"));
    assert!(page.contains("Corte portal"));
    assert!(!page.contains("csgt-layout"));
}

#[laravel::test]
async fn a_client_books_a_free_slot_for_themselves(app: Application) {
    let (client, barber) = (user(CLIENT).await, user(BARBER).await);
    let service = cut().await;
    let day = upcoming(3, 3);

    app.post("/reservar")
        .acting_as(&client)
        .json(request(&service, &barber, day, "10:30"))
        .await
        .assert_created();

    let made = Reservation::query()
        .filter(Reservation::client_id.eq(client.id) & Reservation::service_id.eq(service.id))
        .first()
        .await
        .unwrap()
        .expect("the reservation was written");
    assert_eq!(
        (made.employee_id, made.date, made.status),
        (barber.id, day, ReservationStatus::Pending)
    );
    assert_eq!(made.time.to_string(), "10:30:00");
}

#[laravel::test]
async fn the_client_id_in_the_request_is_ignored(app: Application) {
    let (client, other, barber) = (user(CLIENT).await, user(OTHER_CLIENT).await, user(BARBER).await);
    let service = cut().await;
    let mut body = request(&service, &barber, upcoming(3, 3), "09:00");
    body["client_id"] = json!(other.id);

    app.post("/reservar")
        .acting_as(&client)
        .json(body)
        .await
        .assert_created();

    let made = Reservation::query()
        .filter(Reservation::service_id.eq(service.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(made.client_id, client.id);
}

#[laravel::test]
async fn booking_a_taken_slot_conflicts_and_writes_nothing(app: Application) {
    let (client, other, barber) = (user(CLIENT).await, user(OTHER_CLIENT).await, user(BARBER).await);
    let service = cut().await;
    let day = upcoming(3, 3);
    book(&other, &barber, &service, day, "10:00").await;

    app.post("/reservar")
        .acting_as(&client)
        .json(request(&service, &barber, day, "10:00"))
        .await
        .assert_status(409);

    let mine = Reservation::query()
        .filter(Reservation::client_id.eq(client.id) & Reservation::service_id.eq(service.id))
        .count()
        .await
        .unwrap();
    assert_eq!(mine, 0);
}

#[laravel::test]
async fn bookings_outside_the_hours_the_window_or_the_grid_are_refused(app: Application) {
    let (client, barber) = (user(CLIENT).await, user(BARBER).await);
    let service = cut().await;

    let refused = [
        request(&service, &barber, upcoming(7, 3), "10:00"), // closed day
        request(&service, &barber, civil::date(2020, 1, 7), "10:00"), // the past
        request(&service, &barber, upcoming(2, 45), "10:00"), // beyond the window
        request(&service, &barber, upcoming(3, 3), "10:10"), // off the grid
        request(&service, &barber, upcoming(3, 3), "08:30"), // before opening
        request(&service, &barber, upcoming(3, 3), "19:00"), // after closing
        request(&service, &barber, upcoming(3, 3), "soon"),  // not a time
        json!({ "service_id": service.id }),                 // incomplete
    ];
    for body in refused {
        app.post("/reservar")
            .acting_as(&client)
            .json(body.clone())
            .await
            .assert_status(422);
    }
    assert_eq!(
        Reservation::query()
            .filter(Reservation::client_id.eq(client.id))
            .count()
            .await
            .unwrap(),
        0
    );
}

#[laravel::test]
async fn only_barbers_can_be_booked_and_only_catalog_services(app: Application) {
    let (client, other, barber) = (user(CLIENT).await, user(OTHER_CLIENT).await, user(BARBER).await);
    let service = cut().await;
    let day = upcoming(3, 3);

    app.post("/reservar")
        .acting_as(&client)
        .json(request(&service, &other, day, "10:00"))
        .await
        .assert_status(404);
    let mut unknown = request(&service, &barber, day, "10:00");
    unknown["service_id"] = json!(999_999);
    app.post("/reservar")
        .acting_as(&client)
        .json(unknown)
        .await
        .assert_status(404);
}

#[laravel::test]
async fn a_second_client_taking_the_same_slot_conflicts(app: Application) {
    let (client, other, barber) = (user(CLIENT).await, user(OTHER_CLIENT).await, user(BARBER).await);
    let service = cut().await;
    let day = upcoming(3, 3);

    app.post("/reservar")
        .acting_as(&client)
        .json(request(&service, &barber, day, "12:00"))
        .await
        .assert_created();
    app.post("/reservar")
        .acting_as(&other)
        .json(request(&service, &barber, day, "12:00"))
        .await
        .assert_status(409);
}

// My reservations

#[laravel::test]
async fn my_reservations_lists_only_my_own(app: Application) {
    let (client, other, barber) = (user(CLIENT).await, user(OTHER_CLIENT).await, user(BARBER).await);
    let mine = common::service("Corte de Ana", "15.00", 30).await;
    let theirs = common::service("Barba secreta", "20.00", 30).await;
    book(&client, &barber, &mine, upcoming(3, 3), "09:00").await;
    book(&other, &barber, &theirs, upcoming(3, 3), "10:00").await;

    let page = app.get("/mis-reservas").acting_as(&client).await.assert_ok().text();

    assert!(page.contains("<portal-reservations"));
    assert!(page.contains("Corte de Ana"));
    assert!(
        !page.contains("Barba secreta"),
        "another client's reservation never reaches the page"
    );
    assert!(!page.contains("csgt-layout"));
}

#[laravel::test]
async fn a_client_cancels_their_own_pending_reservation(app: Application) {
    let (client, barber) = (user(CLIENT).await, user(BARBER).await);
    let service = cut().await;
    let reservation = book(&client, &barber, &service, upcoming(3, 3), "09:00").await;

    app.post(format!("/mis-reservas/{}/cancelar", reservation.id))
        .acting_as(&client)
        .json(json!({}))
        .await
        .assert_ok();

    assert_eq!(status_of(&reservation).await, ReservationStatus::Cancelled);
}

#[laravel::test]
async fn a_finished_reservation_cannot_be_cancelled_again(app: Application) {
    let (client, barber) = (user(CLIENT).await, user(BARBER).await);
    let service = cut().await;
    let reservation = book(&client, &barber, &service, upcoming(3, 3), "09:00").await;
    app::services::reservations::complete(reservation.id).await.unwrap();

    app.post(format!("/mis-reservas/{}/cancelar", reservation.id))
        .acting_as(&client)
        .json(json!({}))
        .await
        .assert_status(409);
}

#[laravel::test]
async fn a_client_reschedules_their_own_pending_reservation(app: Application) {
    let (client, barber) = (user(CLIENT).await, user(BARBER).await);
    let service = cut().await;
    let day = upcoming(3, 3);
    let reservation = book(&client, &barber, &service, day, "09:00").await;

    app.get(format!("/mis-reservas/{}/reprogramar", reservation.id))
        .acting_as(&client)
        .await
        .assert_ok()
        .assert_see("portal-booking");
    app.post(format!("/mis-reservas/{}/reprogramar", reservation.id))
        .acting_as(&client)
        .json(json!({ "employee_id": barber.id, "date": day.to_string(), "time": "11:00" }))
        .await
        .assert_ok();

    let moved = Reservation::query()
        .filter(Reservation::id.eq(reservation.id))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(moved.time.to_string(), "11:00:00");
}

#[laravel::test]
async fn rescheduling_into_a_taken_slot_conflicts(app: Application) {
    let (client, other, barber) = (user(CLIENT).await, user(OTHER_CLIENT).await, user(BARBER).await);
    let service = cut().await;
    let day = upcoming(3, 3);
    let mine = book(&client, &barber, &service, day, "09:00").await;
    book(&other, &barber, &service, day, "11:00").await;

    app.post(format!("/mis-reservas/{}/reprogramar", mine.id))
        .acting_as(&client)
        .json(json!({ "employee_id": barber.id, "date": day.to_string(), "time": "11:00" }))
        .await
        .assert_status(409);
}

#[laravel::test]
async fn the_slot_grid_of_a_reschedule_does_not_count_the_reservation_being_moved(app: Application) {
    let (client, barber) = (user(CLIENT).await, user(BARBER).await);
    let service = cut().await;
    let day = upcoming(3, 3);
    let mine = book(&client, &barber, &service, day, "09:00").await;

    let body = app
        .get(format!(
            "/reservar/horarios?service={}&date={day}&reschedule={}",
            service.id, mine.id
        ))
        .acting_as(&client)
        .await
        .assert_ok()
        .json();

    let employee = body["employees"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["id"] == json!(barber.id))
        .unwrap();
    assert!(employee["slots"].as_array().unwrap().contains(&json!("09:00")));
}

// Ownership: another client's reservation does not exist for you

#[laravel::test]
async fn another_clients_reservation_is_a_404_everywhere(app: Application) {
    let (client, other, barber) = (user(CLIENT).await, user(OTHER_CLIENT).await, user(BARBER).await);
    let service = cut().await;
    let day = upcoming(3, 3);
    let theirs = book(&other, &barber, &service, day, "09:00").await;
    let id = theirs.id;

    app.post(format!("/mis-reservas/{id}/cancelar"))
        .acting_as(&client)
        .json(json!({}))
        .await
        .assert_status(404);
    app.get(format!("/mis-reservas/{id}/reprogramar"))
        .acting_as(&client)
        .await
        .assert_status(404);
    app.post(format!("/mis-reservas/{id}/reprogramar"))
        .acting_as(&client)
        .json(json!({ "employee_id": barber.id, "date": day.to_string(), "time": "11:00" }))
        .await
        .assert_status(404);
    app.get(format!(
        "/reservar/horarios?service={}&date={day}&reschedule={id}",
        service.id
    ))
    .acting_as(&client)
    .await
    .assert_status(404);

    assert_eq!(status_of(&theirs).await, ReservationStatus::Pending);
    let untouched = Reservation::query()
        .filter(Reservation::id.eq(id))
        .first()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(untouched.time.to_string(), "09:00:00");
}

#[laravel::test]
async fn a_deleted_reservation_is_a_404_even_for_its_owner(app: Application) {
    let (client, barber) = (user(CLIENT).await, user(BARBER).await);
    let service = cut().await;
    let reservation = book(&client, &barber, &service, upcoming(3, 3), "09:00").await;
    let id = reservation.id;
    laravel::db::query!("UPDATE reservations SET deleted_at = NOW(6) WHERE id = {id}")
        .update()
        .await
        .unwrap();

    app.post(format!("/mis-reservas/{id}/cancelar"))
        .acting_as(&client)
        .json(json!({}))
        .await
        .assert_status(404);
}

// Configuration and injection

fn app_with_short_hours() -> Application {
    app::testing::configure()
        .with_env("SHOP_OPEN", "10:00")
        .with_env("SHOP_CLOSE", "12:00")
        .with_env("SHOP_SLOT_MINUTES", "60")
        .with_env("SHOP_DAYS", "3")
        .create()
}

#[laravel::test(app = app_with_short_hours)]
async fn the_opening_hours_come_from_the_environment(app: Application) {
    let client = user(CLIENT).await;
    let service = cut().await;

    let open = app
        .get(format!(
            "/reservar/horarios?service={}&date={}",
            service.id,
            upcoming(3, 3)
        ))
        .acting_as(&client)
        .await;
    open.assert_json_path("employees.0.slots.0", "10:00");
    open.assert_json_path_where("employees.0.slots", |slots: Vec<String>| slots == ["10:00", "11:00"]);
    let closed = app
        .get(format!(
            "/reservar/horarios?service={}&date={}",
            service.id,
            upcoming(2, 3)
        ))
        .acting_as(&client)
        .await;
    closed.assert_json_path("open", false);
}

#[laravel::test]
async fn names_with_vue_delimiters_or_quotes_stay_data(app: Application) {
    let client = user(CLIENT).await;
    common::service("{{ constructor.constructor('alert(1)')() }} '\"</script>", "10.00", 30).await;

    let home = app.get("/").await.assert_ok().text();
    assert!(
        !home.contains("{{") && !home.contains("'\"</script>"),
        "the home printed a name raw"
    );

    // On the booking page the name travels in a JSON prop: Vue never interpolates attributes, but the JSON must
    // not close the single-quoted attribute or the page.
    let page = app.get("/reservar").acting_as(&client).await.assert_ok().text();
    let start = page.find(":services='").unwrap() + ":services='".len();
    let end = start + page[start..].find('\'').unwrap();
    assert!(
        page[end..].starts_with("'\n    :hours='"),
        "a quote in a name broke out of the prop"
    );
    assert!(!page.contains("'\"</script>"));
    let outside = page.replace(&page[start..end], "");
    assert!(!outside.contains("{{"), "a Vue delimiter reached the page text");
}

#[laravel::test]
async fn a_guest_picking_a_service_returns_to_it_after_logging_in(app: Application) {
    let client = common::user_with_role("vuelve@example.com", roles::CLIENT).await;

    let first = app.get("/reservar?servicio=7").await;
    first.assert_redirect_to("/login");
    app.post("/login")
        .with_cookies_from(&first)
        .form([("email", "vuelve@example.com"), ("password", "password")])
        .await
        .assert_redirect_to("/reservar?servicio=7")
        .assert_authenticated_as(&client);
}

#[laravel::test]
async fn a_guest_picking_a_service_returns_to_it_after_registering(app: Application) {
    let first = app.get("/reservar?servicio=7").await;
    first.assert_redirect_to("/login");
    let registered = app
        .post("/register")
        .with_cookies_from(&first)
        .form([
            ("name", "Nueva Persona"),
            ("email", "nueva@example.com"),
            ("password", "una-clave-larga-0123"),
            ("password_confirmation", "una-clave-larga-0123"),
        ])
        .await;
    registered.assert_redirect_to("/inicio");
    app.get("/inicio")
        .with_cookies_from(&registered)
        .await
        .assert_redirect_to("/reservar?servicio=7");
}
