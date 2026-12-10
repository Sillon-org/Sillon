mod sillon;

pub use sillon::sillon;

use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // User::factory().count(10).create().await?;

    let email = demo_email();

    create!(User::factory() {
        name: "Test User",
        email: email.as_str(),
    })
    .await?;
    sillon().await?;

    Ok(())
}

fn demo_email() -> String {
    std::env::var("SEED_USER_EMAIL")
        .ok()
        .filter(|e| !e.is_empty())
        .unwrap_or_else(|| "demo@sillon.test".to_string())
}
