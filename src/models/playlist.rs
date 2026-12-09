use laravel::model::{BelongsTo, BelongsToMany, model};
use laravel::time::Timestamp;

use crate::models::{Track, User};

#[model]
pub struct Playlist {
    pub id: u64,
    pub user_id: u64,
    pub title: String,
    pub description: Option<String>,
    #[default]
    pub is_public: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to_many]
    pub tracks: BelongsToMany<Track>,
}
