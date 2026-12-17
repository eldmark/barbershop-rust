use laravel::prelude::*;
use laravel::view::View;

/// The page after login. Its permission is `index.index`, declared where the route is registered.
pub async fn index() -> View {
    view("home", data! { laravel_version => laravel::VERSION })
}
