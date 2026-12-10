use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Follow {
    pub id: u64,
    pub follower_id: u64,
    pub followed_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
