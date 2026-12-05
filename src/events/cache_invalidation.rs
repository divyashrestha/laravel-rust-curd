use laravel::event::{Event, listener};

/// Event dispatched when a post is created, updated, or deleted.
#[derive(Event, Clone)]
pub struct PostChanged {
    pub slug: String,
    pub action: PostAction,
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub enum PostAction {
    Created,
    Updated,
    Deleted,
    Published,
    Archived,
}

/// Event dispatched when a category is created, updated, or deleted.
#[derive(Event, Clone)]
pub struct CategoryChanged {
    pub action: CategoryAction,
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub enum CategoryAction {
    Created,
    Updated,
    Deleted,
}

/// Event dispatched when a tag is created, updated, or deleted.
#[derive(Event, Clone)]
pub struct TagChanged {
    pub action: TagAction,
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub enum TagAction {
    Created,
    Updated,
    Deleted,
}

/// Event dispatched when media is uploaded or deleted.
#[derive(Event, Clone)]
pub struct MediaChanged {
    pub action: MediaAction,
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub enum MediaAction {
    Uploaded,
    Deleted,
}

/// Listener that invalidates post-related caches when a post changes.
#[listener]
pub async fn invalidate_post_cache(event: Event<PostChanged>) -> laravel::Result<()> {
    let slug = event.slug.clone();
    crate::services::cache::invalidate_post_caches(Some(&slug)).await
}

/// Listener that invalidates category caches when a category changes.
#[listener]
pub async fn invalidate_category_cache(_event: Event<CategoryChanged>) -> laravel::Result<()> {
    crate::services::cache::invalidate_category_caches().await
}

/// Listener that invalidates tag caches when a tag changes.
#[listener]
pub async fn invalidate_tag_cache(_event: Event<TagChanged>) -> laravel::Result<()> {
    crate::services::cache::invalidate_tag_caches().await
}

/// Listener that invalidates media caches when media changes.
#[listener]
pub async fn invalidate_media_cache(_event: Event<MediaChanged>) -> laravel::Result<()> {
    crate::services::cache::invalidate_media_caches().await
}
