use laravel::prelude::*;

/// The app has no public landing page: guests are sent to the login screen by `/home`.
pub async fn show() -> Redirect {
    Redirect::to("/home")
}
