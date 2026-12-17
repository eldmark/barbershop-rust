use csgt_auth::Registered;
use laravel::event::{Event, listener};

use crate::events::ExampleEvent;
use crate::roles;

#[listener]
pub async fn handle_example(event: Event<ExampleEvent>) {
    tracing::info!(id = event.id, "Example event received");
}

/// Registration gives the client role. `Registered` runs inside the register transaction, so an error here
/// rolls the new user back.
#[listener]
pub async fn give_new_users_the_client_role(event: Event<Registered>) -> laravel::Result<()> {
    roles::give_client_role(event.user_id).await
}
