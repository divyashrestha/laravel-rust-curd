use laravel::model::{BelongsTo, HasMany, model};

use crate::models::{Post, User};

#[model]
pub struct Category {
    pub id: u64,
    pub uuid: laravel::str::Uuid,
    pub name: String,
    pub slug: String,
    pub created_at: laravel::time::Timestamp,
    pub updated_at: laravel::time::Timestamp,

    #[has_many]
    pub posts: HasMany<Post>,
}

#[laravel::auth::policy]
impl CategoryPolicy {
    pub fn view(user: Option<&crate::models::User>) -> bool {
        true // Public can view
    }

    pub fn manage(user: &crate::models::User) -> bool {
        user.is_admin() || user.is_editor()
    }
}

pub struct CategoryPolicy;