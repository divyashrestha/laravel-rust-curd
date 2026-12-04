use laravel::model::{BelongsTo, BelongsToMany, HasMany, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{Category, Comment, Media, Tag, User};

#[model(searchable)]
pub struct Post {
    pub id: u64,
    pub uuid: Uuid,
    pub user_id: u64,
    pub category_id: Option<u64>,
    #[search]
    pub title: String,
    pub slug: String,
    pub excerpt: Option<String>,
    #[search(full_text)]
    pub markdown_body: String,
    pub html_body: String,
    // pub featured_media_id: Option<u64>,
    #[search(filterable)]
    pub status: String,
    #[search(filterable, sortable)]
    pub published_at: Option<Timestamp>,
    pub scheduled_at: Option<Timestamp>,
    pub reading_time_minutes: u32,
    pub view_count: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub category: BelongsTo<Option<Category>>,
    // #[belongs_to(foreign_key = "featured_media_id", owner_key = "id")]
    // pub media: BelongsTo<Option<Media>>,
    #[has_many]
    pub comments: HasMany<Comment>,
    #[belongs_to_many]
    pub tags: BelongsToMany<Tag>,
}

impl laravel::search::Searchable for Post {}

#[laravel::auth::policy]
impl PostPolicy {
    pub fn view(user: Option<&User>, post: &Post) -> bool {
        post.status == "published"
            && post
                .published_at
                .is_some_and(|p| p <= laravel::now().timestamp())
            || user.is_some_and(|u| u.id == post.user_id)
            || user.is_some_and(|u| u.is_admin() || u.is_editor())
    }

    pub fn create(user: &User) -> bool {
        user.is_author() || user.is_editor() || user.is_admin()
    }

    pub fn update(user: &User, post: &Post) -> bool {
        user.id == post.user_id || user.is_editor() || user.is_admin()
    }

    pub fn delete(user: &User, post: &Post) -> bool {
        user.id == post.user_id || user.is_editor() || user.is_admin()
    }

    pub fn publish(user: &User, post: &Post) -> bool {
        user.id == post.user_id || user.is_editor() || user.is_admin()
    }
}

pub struct PostPolicy;