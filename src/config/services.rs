use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Clone, Section)]
pub struct Spotify {
    #[env("SPOTIFY_CLIENT_ID", required)]
    pub client_id: String,
    #[env("SPOTIFY_CLIENT_SECRET", required)]
    pub client_secret: String,
}
