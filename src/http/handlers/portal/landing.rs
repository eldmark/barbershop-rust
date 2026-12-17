use laravel::db;
use laravel::prelude::*;

use crate::models::User;
use crate::roles;

/// Where login and registration lead: clients go to their reservations, staff to the panel.
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    // The role of a new account is given by `share_layout` on this same request.
    let user_id = user.id;
    let client = roles::CLIENT;
    let others = db::query!(
        "SELECT COUNT(*) FROM user_roles JOIN roles ON roles.id = user_roles.role_id
         WHERE user_roles.user_id = {user_id} AND roles.name <> {client}"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    Ok(Redirect::to(if others == 0 { "/mis-reservas" } else { "/home" }))
}
