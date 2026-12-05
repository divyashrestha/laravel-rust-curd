use laravel::model::{BelongsTo, model};

use crate::models::User;

#[model]
pub struct Media {
    pub id: u64,
    pub uuid: laravel::str::Uuid,
    pub user_id: u64,
    pub disk: String,
    pub path: String,
    pub original_name: String,
    pub mime: String,
    pub size: u64,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub variants: Option<serde_json::Value>,
    pub created_at: laravel::time::Timestamp,
    pub updated_at: laravel::time::Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[laravel::auth::policy]
impl MediaPolicy {
    pub fn view(_user: Option<&User>, _media: &Media) -> bool {
        true // Public can view uploaded media
    }

    pub fn upload(user: &User) -> bool {
        user.is_author() || user.is_editor() || user.is_admin()
    }

    pub fn delete(user: &User, media: &Media) -> bool {
        user.id == media.user_id || user.is_admin() || user.is_editor()
    }
}

pub struct MediaPolicy;
