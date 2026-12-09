use laravel::inertia::{self, Page, props};

use crate::models::Playlist;

pub async fn show() -> laravel::Result<Page> {
    let playlists = Playlist::query().with(Playlist::user).get().await?;
    let titles: Vec<String> = playlists
        .iter()
        .map(|p| format!("{} · par {}", p.title, p.user.name))
        .collect();

    Ok(inertia::render("sillon", props! { titles }))
}
