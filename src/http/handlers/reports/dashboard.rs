use laravel::prelude::*;
use laravel::view::View;

use crate::services::panel;

/// `GET /reports/dashboard`: today's numbers.
pub async fn index() -> laravel::Result<View> {
    let board = panel::dashboard(laravel::time::today()).await?;

    Ok(view("reports.dashboard", data! { board => board }))
}
