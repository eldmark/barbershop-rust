use csgt_cancerbero::Cancerbero;
use laravel::http::{Next, middleware};
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;
use crate::roles;

/// Gives every page its layout data: the logged-in user and the menu of their roles.
#[middleware]
pub async fn share_layout(request: Request, next: Next) -> laravel::Result<Response> {
    if let Some(user) = request.user::<User>().await? {
        roles::ensure_a_role(user.id).await?;
        laravel::view::share("user", json!({ "name": user.name, "email": user.email }));
        let menu = Cancerbero::<User>::menu_nodes(&request, url, str::to_owned).await?;
        laravel::view::share("menu", menu);
    }

    Ok(next.run(request).await)
}

/// The URL of a menu entry: `catalogs.users.index` is `/catalogs/users`, and `index.index` is the home page.
fn url(route: &str) -> String {
    match route.strip_suffix(".index") {
        Some("index") => "/home".to_owned(),
        Some(module) => format!("/{}", module.replace('.', "/")),
        None => format!("/{}", route.replace('.', "/")),
    }
}
