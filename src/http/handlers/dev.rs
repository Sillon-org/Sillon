use laravel::prelude::*;

use crate::jobs::FetchRecentPlays;
use crate::models::{Follow, Playlist, User};

pub async fn spotify_sync(Authenticated(user): Authenticated<User>) -> laravel::Result<String>{
    FetchRecentPlays { user_id: user.id}.dispatch().await?;
    Ok("Job envoyé".to_string())
}

pub async fn slug_test()-> String{
    slug::slugify("Emergents près de chez toi")
}

pub async fn schema_check() -> laravel::Result<String> {
    let mut out = String::new();

    // Chaque playlist avec son propriétaire et ses titres.
    let playlists = Playlist::query()
        .with((Playlist::user, Playlist::tracks))
        .get()
        .await?;
    for p in &playlists {
        out += &format!("{} (par {}) : {} titre(s)\n", p.title, p.user.name, p.tracks.len());
    }

    // Les abonnements : pas de relation déclarée, on retrouve chaque utilisateur à la main.
    for f in Follow::all().await? {
        let a = User::find_or_fail(f.follower_id).await?;
        let b = User::find_or_fail(f.followed_id).await?;
        out += &format!("{} suit {}\n", a.name, b.name);
    }

    Ok(out)
}