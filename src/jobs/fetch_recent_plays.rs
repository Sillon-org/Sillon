use crate::config::services::Spotify;
use crate::models::User;
use laravel::http::client;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use serde::{Deserialize, Serialize};

// Reponse de spotify quand on rafraichie le token
#[derive(Deserialize)]
//on veut recuperer le token dans les données json que nous envoie spotify
struct Refreshed {
    access_token: String,
}

// parametre de l'url : ?limit=50
#[derive(Serialize)]
// on envoie a spotify une limite du nombre de titre qu'on veut recuperer, donc on declare le type qu'on va envoyer
struct PlayedQuery {
    limit: u32,
}

#[derive(Deserialize)]
struct PlayedResponse {
    // ce sera la reponse de spotify, Vec est une liste qui peut grandir qui aura ici des playItem
    items: Vec<PlayItem>,
}

// Form du json des titres ecoutés
#[derive(Deserialize)]
struct PlayItem {
    // c'est les items de la liste que nous donne spotify
    played_at: String,
    track: SpotifyTrack,
}
#[derive(Deserialize)]
struct SpotifyTrack {
    id: String,
    name: String,
    artists: Vec<SpotifyArtist>,
}

#[derive(Deserialize)]
struct SpotifyArtist {
    name: String,
}

#[derive(Queueable)]
// rend le struct utilisable comme job en prenant l'id du user afin que tout ce s'execture sur le coté
pub struct FetchRecentPlays {
    pub user_id: u64,
}

#[job]
// impl permet de dire qu'on va ecrire le comportement de ce struct
impl FetchRecentPlays {
    async fn handle(self) -> laravel::Result<()> {
        let user = User::find_or_fail(self.user_id).await?;
        let Some(token) = &user.spotify_token else {
            return Ok(());
        };
        let Some(refresh) = &token.refresh else {
            return Ok(());
        };
        let (client_id, client_secret) = {
            let config = laravel::config();
            let cfg = config.section::<Spotify>();
            (cfg.client_id.clone(), cfg.client_secret.clone())
        };

        // echange le refresh token contre un access token neuf
        let fresh: Refreshed = client::post("https://accounts.spotify.com/api/token")
            .basic_auth(&client_id, &client_secret)
            .form([("grant_type", "refresh_token"), ("refresh_token", refresh.as_str())])
            .ensure_successful()
            .await?
            .json()?;

        // lire les 50 derniers titres ecoutés
        let played: PlayedResponse = client::get("https://api.spotify.com/v1/me/player/recently-played")
            .query(PlayedQuery { limit: 50 })
            .token(&fresh.access_token)
            .timeout(10.seconds())
            .ensure_successful()
            .await?
            .json()?;

        println!("{} : {} titres reçus", user.name, played.items.len());
        for item in played.items.iter().take(5) {
            let artists: Vec<&str> = item.track.artists.iter().map(|a| a.name.as_str()).collect();
            println!(
                "{} | {} - {} ({})",
                item.played_at,
                artists.join(", "),
                item.track.name,
                item.track.id
            );
        }
        Ok(())
    }
}
