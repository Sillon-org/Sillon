mod sillon;

pub use sillon::sillon;

use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // User::factory().count(10).create().await?;

    create!(User::factory() {
        name: "Test User",
        email: "samuelgallianiroyer@gmail.com",
    })
    .await?;
    sillon().await?;

    Ok(())
}
