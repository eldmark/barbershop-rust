mod demo;

use laravel::db::seeder;

use crate::roles;
use crate::sections::SECTIONS;

/// Modules, permissions and menus, the god user, the barbershop roles, then the demo data. The order matters: the god user is granted the module
/// permissions that exist when it is seeded. It needs `CSGT_GOD_PASSWORD` (`laravel csgt:god --init` writes it).
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    csgt_cancerbero::seed::all(SECTIONS).await?;

    csgt_cancerbero::seed::god_user().await?;

    // The god user takes role ids 1 and 2 first; the barbershop roles follow.
    roles::seed().await?;

    // The demo barbershop, when DEMO_PASSWORD is set.
    demo::seed().await
}
