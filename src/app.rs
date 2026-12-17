use std::sync::Arc;

use csgt_cancerbero::CancerberoPermissions;
use csgt_crud::Permissions;
use laravel::container::Registrar;
use laravel::foundation::{ApplicationBuilder, ServiceProvider};
use laravel::{Application, model};

use crate::http::middleware::share_layout;
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

/// Binds the CRUD buttons to the permissions of the user's roles. It goes after `CrudServiceProvider`.
struct AppServices;

impl ServiceProvider for AppServices {
    fn register(&self, app: &mut Registrar) {
        app.singleton_as(async |_| Ok(Arc::new(CancerberoPermissions::<User>::new()) as Arc<dyn Permissions>));
    }
}

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(csgt_cancerbero::CancerberoServiceProvider);
            providers.add(csgt_crud::CrudServiceProvider);
            providers.add(csgt_auth::AuthServiceProvider::<User>::new());
            providers.add(csgt_utils::admin::AdminServiceProvider);
            providers.add(AppServices);
        })
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, config| {
            auth.session::<model::Users<User>>();
            csgt_auth::pages(auth, config);
        })
        .with_views(|views, config| {
            views.share("app_name", config.app.name.clone());
            views.minijinja(crate::view::configure);
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(share_layout);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
