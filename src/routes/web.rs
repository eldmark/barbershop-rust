use csgt_cancerbero::{Cancerbero, RoutePermission};
use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::handlers::home;
use crate::http::handlers::portal::{cancellations, home as portal_home, landing, reschedules, reservations, slots};
use crate::models::User;

type Acl = Cancerbero<User>;

pub fn routes(route: &mut Router) {
    // The public portal. Login and registration lead to `/inicio`, which sends clients to their reservations.
    route.get("/", portal_home::show);
    route.get("/inicio", landing::show).middleware(Authenticate);

    // Every route of the group needs a login and the permission its handler's path names
    // (`app::http::handlers::catalogs::clients::edit` needs `catalogs.clients.edit`).
    route.middleware((Authenticate, Acl::new())).group(|route| {
        route.get("/home", home::index).permission(Acl::requires("index.index"));
        super::panel::routes(route);
    });

    // The portal's private pages. A client only reaches their own reservations (the handlers scope every lookup).
    route.middleware((Authenticate, Acl::new())).group(|route| {
        route.get("/mis-reservas", reservations::index);
        route.get("/reservar", reservations::create);
        route.post("/reservar", reservations::store);
        route
            .get("/reservar/horarios", slots::index)
            .permission(Acl::requires("portal.reservations.create"));
        route
            .post("/mis-reservas/{id}/cancelar", cancellations::store)
            .permission(Acl::requires("portal.reservations.update"));
        route
            .get("/mis-reservas/{id}/reprogramar", reschedules::create)
            .permission(Acl::requires("portal.reservations.update"));
        route
            .post("/mis-reservas/{id}/reprogramar", reschedules::store)
            .permission(Acl::requires("portal.reservations.update"));
    });

    // Users, roles and profile of csgt-utils: they declare their own permissions.
    csgt_utils::admin::routes::<User>(route);

    route.fallback(async || laravel::abort(404));
}
