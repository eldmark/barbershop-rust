//! End to end: the app as `scripts/setup.sh` leaves it (migrated, seeded, god user), driven through HTTP.

use app::models::User;
use app::testing::{GOD_EMAIL, GOD_PASSWORD};
use laravel::model::create;
use laravel::testing::prelude::*;

/// A user holding a role with the given permissions.
async fn user_with(email: &str, permissions: &[&str]) -> laravel::Result<User> {
    let user = create!(User {
        name: email,
        email,
        password: "password"
    })
    .await?;
    let user_id = user.id;
    let role = format!("role-{email}");
    laravel::db::query!("INSERT INTO roles (name, description) VALUES ({role}, {role})")
        .insert()
        .await?;
    let role_id = laravel::db::query!("SELECT id FROM roles WHERE name = {role}")
        .scalar::<u64>()
        .await?
        .unwrap();
    laravel::db::query!("INSERT INTO user_roles (user_id, role_id) VALUES ({user_id}, {role_id})")
        .insert()
        .await?;
    for &permission in permissions {
        laravel::db::query!(
            "INSERT INTO role_module_permissions (role_id, module_permission) VALUES ({role_id}, {permission})"
        )
        .insert()
        .await?;
    }

    Ok(user)
}

#[laravel::test]
async fn the_god_user_logs_in_sees_the_full_menu_and_opens_the_users_list(app: Application) -> laravel::Result<()> {
    let god = User::query()
        .filter(User::email.eq(GOD_EMAIL))
        .first()
        .await?
        .expect("the god user is seeded");
    app.post("/login")
        .form([("email", GOD_EMAIL), ("password", GOD_PASSWORD)])
        .await
        .assert_redirect_to("/inicio")
        .assert_authenticated_as(&god);

    let home = app.get("/home").acting_as(&god).await.assert_ok().text();
    for label in [
        "Inicio",
        "Operación",
        "Reservas",
        "Ventas",
        "Inventario",
        "Productos",
        "Catálogos",
        "Usuarios",
        "Roles",
        "Reportes",
    ] {
        assert!(home.contains(label), "the menu has {label}");
    }
    app.get("/catalogs/users")
        .acting_as(&god)
        .await
        .assert_ok()
        .assert_see("crud-index");
    app.get("/catalogs/roles").acting_as(&god).await.assert_ok();
    app.get("/profile").acting_as(&god).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_user_sees_only_the_modules_of_their_role_and_gets_401_elsewhere(app: Application) -> laravel::Result<()> {
    let clerk = user_with(
        "clerk@example.com",
        &["index.index", "catalogs.services.index", "catalogs.services.data"],
    )
    .await?;

    let home = app.get("/home").acting_as(&clerk).await.assert_ok().text();
    assert!(home.contains("Servicios"));
    assert!(!home.contains("Usuarios") && !home.contains("Roles"));
    app.get("/catalogs/users").acting_as(&clerk).await.assert_status(401);
    app.get("/catalogs/roles").acting_as(&clerk).await.assert_status(401);

    Ok(())
}

#[laravel::test]
async fn guests_go_to_the_login_screen(app: Application) {
    app.get("/home").await.assert_redirect_to("/login");
    app.get("/login").await.assert_ok().assert_see("csgt-login");
    app.get("/register").await.assert_ok().assert_see("csgt-register");
}

#[laravel::test]
async fn an_inactive_user_cannot_log_in(app: Application) -> laravel::Result<()> {
    let user = user_with("gone@example.com", &["index.index"]).await?;
    let id = user.id;
    laravel::db::query!("UPDATE users SET active = 0 WHERE id = {id}")
        .update()
        .await?;

    app.post("/login")
        .from("/login")
        .form([("email", "gone@example.com"), ("password", "password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}
