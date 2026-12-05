use laravel::model::{BelongsTo, HasMany, model};

use crate::models::{Post, User};

#[model]
pub struct Comment {
    pub id: u64,
    pub uuid: laravel::str::Uuid,
    pub post_id: u64,
    pub user_id: u64,
    pub parent_comment_id: Option<u64>,
    pub body: String,
    pub status: String,
    pub created_at: laravel::time::Timestamp,
    pub updated_at: laravel::time::Timestamp,
    pub deleted_at: Option<laravel::time::Timestamp>,

    #[belongs_to]
    pub post: BelongsTo<Post>,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to(foreign_key = "parent_comment_id")]
    pub parent: BelongsTo<Option<Comment>>,
    #[has_many(foreign_key = "parent_comment_id")]
    pub replies: HasMany<Comment>,
}

#[laravel::auth::policy]
impl CommentPolicy {
    pub fn view(user: Option<&User>, comment: &Comment) -> bool {
        comment.status == "approved"
            || user.is_some_and(|u| u.id == comment.user_id)
            || user.is_some_and(|u| u.is_admin() || u.is_editor())
    }

    pub fn create(user: &User) -> bool {
        user.email_verified_at.is_some()
    }

    pub fn update(user: &User, comment: &Comment) -> bool {
        user.id == comment.user_id || user.is_admin() || user.is_editor()
    }

    pub fn delete(user: &User, comment: &Comment) -> bool {
        user.id == comment.user_id || user.is_admin() || user.is_editor()
    }

    pub fn approve(user: &User, _comment: &Comment) -> bool {
        user.is_admin() || user.is_editor()
    }
}

pub struct CommentPolicy;
