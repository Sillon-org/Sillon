use laravel::prelude::*;

use crate::jobs::FetchRecentPlays;
use crate::models::User;

pub async fn spotify_sync(Authenticated(user): Authenticated<User>) -> laravel::Result<String>{
    FetchRecentPlays { user_id: user.id}.dispatch().await?;
    Ok("Job envoyé".to_string())
}