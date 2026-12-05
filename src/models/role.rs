use laravel::model::{HasMany, model};

use crate::models::User;

#[model]
pub struct Role {
    pub id: u64,
    pub name: String,
    pub created_at: laravel::time::Timestamp,
    pub updated_at: laravel::time::Timestamp,

    #[has_many]
    pub users: HasMany<User>,
}

#[laravel::auth::policy]
impl RolePolicy {
    pub fn view(_user: &crate::models::User) -> bool {
        false // Roles aren't publicly visible
    }

    pub fn manage(user: &crate::models::User) -> bool {
        user.is_admin()
    }
}

pub struct RolePolicy;
