use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Track {
    pub id: u64,
    pub title: String,
    pub artist_name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
