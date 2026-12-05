use laravel::model::{BelongsToMany, model};

use crate::models::Post;

#[model]
pub struct Tag {
    pub id: u64,
    pub uuid: laravel::str::Uuid,
    pub name: String,
    pub slug: String,
    pub created_at: laravel::time::Timestamp,
    pub updated_at: laravel::time::Timestamp,

    #[belongs_to_many]
    pub posts: BelongsToMany<Post>,
}

#[laravel::auth::policy]
impl TagPolicy {
    pub fn view(_user: Option<&crate::models::User>) -> bool {
        true // Public can view
    }

    pub fn manage(user: &crate::models::User) -> bool {
        user.is_admin() || user.is_editor()
    }
}

pub struct TagPolicy;
