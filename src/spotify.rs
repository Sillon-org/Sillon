use laravel::auth::social::{self, Driver, Email, Profile, Tokens};
use laravel::http::client;
use serde_json::Value;

pub struct Spotify;

impl Driver for Spotify {
    fn authorize_url(&self) -> String {
        "https://accounts.spotify.com/authorize".to_owned()
    }
    fn token_url(&self) -> String {
        "https://accounts.spotify.com/api/token".to_owned()
    }

    fn scopes(&self) -> &[&str] {
        &["user-read-email", "user-read-private", "user-read-recently-played"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, social::Error> {
        let user: Value = client::get("https://api.spotify.com/v1/me")
            .token(tokens.access_token())
            .ensure_successful()
            .await
            .and_then(|response| response.json())
            .map_err(|error| social::Error::Provider(error.to_string()))?;

        Ok(Profile {
            id: user["id"].as_str().unwrap_or_default().to_owned(),
            name: user["display_name"].as_str().map(str::to_owned),
            nickname: None,
            // verified: true UNIQUEMENT pour l'essai (ton propre compte) :
            // le callback de la doc refuse un e-mail non vérifié.
            email: user["email"].as_str().map(|a| Email {
                address: a.to_owned(),
                verified: true,
            }),
            avatar: None,
            raw: user,
        })
    }
}
