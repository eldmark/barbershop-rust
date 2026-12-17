//! The five roles and what each may do, taken from the role checks of the original application.

use app::models::User;
use laravel::testing::prelude::*;
use serde_json::json;

async fn grants(role: &str) -> laravel::Result<Vec<String>> {
    let rows = laravel::db::query!(
        "SELECT module_permission FROM role_module_permissions
         JOIN roles ON roles.id = role_module_permissions.role_id WHERE roles.name = {role}"
    )
    .select()
    .await?;

    Ok(rows
        .iter()
        .map(|row| row.try_get("module_permission").unwrap())
        .collect())
}

/// (role, permissions it holds, permissions it must not hold)
const EXPECTED: &[(&str, &[&str], &[&str])] = &[
    (
        "manager",
        &[
            "inventory.products.update",
            "inventory.restock.store",
            "operation.invoices.store",
            "catalogs.services.destroy",
            "operation.sales.index",
            "operation.sales.destroy",
            "reports.dashboard.index",
        ],
        &[
            "operation.sales.store",
            "catalogs.users.index",
            "catalogs.roles.index",
            "inventory.categories.store",
        ],
    ),
    (
        "employee",
        &[
            "operation.sales.store",
            "operation.reservations.update",
            "inventory.products.index",
            "catalogs.users.index",
        ],
        &[
            "operation.sales.destroy",
            "inventory.products.update",
            "inventory.restock.store",
            "operation.invoices.store",
        ],
    ),
    (
        "cashier",
        &[
            "operation.sales.store",
            "operation.invoices.store",
            "operation.reservations.index",
        ],
        &[
            "operation.reservations.update",
            "operation.sales.destroy",
            "inventory.products.update",
            "catalogs.users.index",
        ],
    ),
    (
        "client",
        &["index.index", "portal.reservations.store", "portal.reservations.update"],
        &[
            "operation.reservations.index",
            "operation.sales.index",
            "inventory.products.index",
            "catalogs.users.index",
        ],
    ),
];

#[laravel::test]
async fn each_role_holds_the_permissions_of_the_original_checks(_app: Application) -> laravel::Result<()> {
    for &(role, holds, lacks) in EXPECTED {
        let granted = grants(role).await?;
        for permission in holds {
            assert!(granted.iter().any(|g| g == permission), "{role} holds {permission}");
        }
        for permission in lacks {
            assert!(!granted.iter().any(|g| g == permission), "{role} lacks {permission}");
        }
    }

    Ok(())
}

#[laravel::test]
async fn admin_holds_every_module_permission(_app: Application) -> laravel::Result<()> {
    let all = laravel::db::query!("SELECT COUNT(*) FROM module_permissions")
        .scalar::<i64>()
        .await?
        .unwrap();
    let admin = grants("admin").await?;

    assert!(all > 30);
    assert_eq!(admin.len() as i64, all);

    Ok(())
}

#[laravel::test]
async fn registering_creates_a_client_who_sees_only_the_portal(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .json(json!({
            "name": "Nuevo Cliente",
            "email": "nuevo@example.com",
            "password": "una-clave-larga-1",
            "password_confirmation": "una-clave-larga-1"
        }))
        .await
        .assert_status(201);

    let user = User::query()
        .filter(User::email.eq("nuevo@example.com"))
        .first()
        .await?
        .unwrap();
    let roles = laravel::db::query!(
        "SELECT roles.name FROM roles JOIN user_roles ON user_roles.role_id = roles.id
         JOIN users ON users.id = user_roles.user_id WHERE users.email = 'nuevo@example.com'"
    )
    .select()
    .await?;
    let roles: Vec<String> = roles.iter().map(|row| row.try_get("name").unwrap()).collect();
    assert_eq!(
        roles,
        ["client"],
        "the listener gives the role inside the register transaction"
    );
    let home = app.get("/home").acting_as(&user).await.assert_ok().text();
    assert!(home.contains("Mis reservas"));
    assert!(!home.contains("Ventas"));
    app.get("/catalogs/users").acting_as(&user).await.assert_status(401);

    Ok(())
}
