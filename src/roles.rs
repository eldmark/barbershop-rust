//! The five roles of the barbershop and the permissions each one holds.
//!
//! This replaces the `role`, `permission` and `role_permission` tables of the original, whose rules lived in the
//! Elysia route guards (`createRoleGuard`) and the PostgreSQL `GRANT`s. `docs/parity.md` maps each one.

use laravel::db;

/// The permissions of one module: `(module, permission names)`.
type Grant = (&'static str, &'static [&'static str]);

pub struct RoleDef {
    pub name: &'static str,
    pub description: &'static str,
    /// `None` grants every module permission.
    pub grants: Option<&'static [Grant]>,
}

const READ: &[&str] = &["index", "data", "detail"];
const ALL: &[&str] = &[
    "index", "data", "detail", "create", "store", "edit", "update", "destroy",
];
const STORE: &[&str] = &["store"];

pub const ROLES: &[RoleDef] = &[
    RoleDef {
        name: "admin",
        description: "Administrador",
        grants: None,
    },
    RoleDef {
        name: "manager",
        description: "Gerente",
        grants: Some(&[
            ("index", &["index"]),
            ("reports.dashboard", &["index"]),
            ("operation.reservations", READ),
            ("operation.sales", &["index", "data", "detail", "destroy"]),
            ("operation.invoices", STORE),
            ("inventory.products", ALL),
            ("inventory.restock", STORE),
            ("inventory.categories", READ),
            ("inventory.suppliers", READ),
            ("catalogs.services", ALL),
        ]),
    },
    RoleDef {
        name: "employee",
        description: "Empleado",
        grants: Some(&[
            ("index", &["index"]),
            (
                "operation.reservations",
                &["index", "data", "detail", "create", "store", "edit", "update"],
            ),
            ("operation.sales", &["index", "data", "detail", "create", "store"]),
            ("inventory.products", READ),
            ("catalogs.services", READ),
            ("catalogs.users", READ),
        ]),
    },
    RoleDef {
        name: "cashier",
        description: "Cajero",
        grants: Some(&[
            ("index", &["index"]),
            ("operation.reservations", READ),
            ("operation.sales", &["index", "data", "detail", "create", "store"]),
            ("operation.invoices", STORE),
            ("inventory.products", READ),
            ("catalogs.services", READ),
        ]),
    },
    RoleDef {
        name: "client",
        description: "Cliente",
        grants: Some(&[
            ("index", &["index"]),
            ("portal.reservations", &["index", "data", "create", "store", "update"]),
        ]),
    },
];

/// The role that registration and users without a role get.
pub const CLIENT: &str = "client";

/// Creates the roles that are missing and replaces each one's grants with the ones above. Run it after
/// `csgt_cancerbero::seed::all` (the grants name module permissions) and after `seed::god_user` (which takes ids 1 and 2).
///
/// # Errors
///
/// Fails when the database does.
pub async fn seed() -> laravel::Result<()> {
    for role in ROLES {
        let (name, description) = (role.name, role.description);
        db::query!(
            "INSERT INTO roles (name, description, created_at, updated_at)
             SELECT {name}, {description}, NOW(6), NOW(6) FROM DUAL
             WHERE NOT EXISTS (SELECT 1 FROM roles WHERE name = {name})"
        )
        .statement()
        .await?;
        let role_id = db::query!("SELECT id FROM roles WHERE name = {name}")
            .scalar::<u64>()
            .await?
            .expect("the role was just inserted");

        db::query!("DELETE FROM role_module_permissions WHERE role_id = {role_id}")
            .delete()
            .await?;
        match role.grants {
            None => {
                db::query!(
                    "INSERT INTO role_module_permissions (role_id, module_permission, created_at, updated_at)
                     SELECT {role_id}, name, NOW(6), NOW(6) FROM module_permissions"
                )
                .statement()
                .await?;
            }
            Some(grants) => {
                for (module, permissions) in grants {
                    for permission in *permissions {
                        let granted = format!("{module}.{permission}");
                        db::query!(
                            "INSERT INTO role_module_permissions (role_id, module_permission, created_at, updated_at)
                             SELECT {role_id}, name, NOW(6), NOW(6) FROM module_permissions WHERE name = {granted}"
                        )
                        .statement()
                        .await?;
                    }
                }
            }
        }
    }

    Ok(())
}

/// Gives the client role to a user who holds no role. csgt-auth's registration inserts the user with raw SQL and
/// fires no event to hook, so `share_layout` calls this for the logged-in user (one indexed lookup).
///
/// # Errors
///
/// Fails when the database does.
pub async fn ensure_a_role(user_id: u64) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO user_roles (user_id, role_id, created_at, updated_at)
         SELECT {user_id}, id, NOW(6), NOW(6) FROM roles WHERE name = {CLIENT}
         AND NOT EXISTS (SELECT 1 FROM user_roles WHERE user_id = {user_id})"
    )
    .statement()
    .await?;

    Ok(())
}
