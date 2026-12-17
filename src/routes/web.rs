use csgt_cancerbero::{Cancerbero, RoutePermission};
use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::handlers::{home, welcome};
use crate::models::User;

type Acl = Cancerbero<User>;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    // Every route of the group needs a login and the permission its handler's path names
    // (`app::http::handlers::catalogs::clients::edit` needs `catalogs.clients.edit`).
    route.middleware((Authenticate, Acl::new())).group(|route| {
        route.get("/home", home::index).permission(Acl::requires("index.index"));
        super::panel::routes(route);
    });

    // Users, roles and profile of csgt-utils: they declare their own permissions.
    csgt_utils::admin::routes::<User>(route);

    route.fallback(async || laravel::abort(404));
}
