use laravel::cache::{get, put, forget};
use laravel::prelude::*;
use laravel::time::ToSpan;

use crate::models::{Post, Category, Tag, Media};

/// Cache TTL (5 minutes).
fn cache_ttl() -> laravel::time::Span {
    5.minutes()
}

/// Cache key prefixes.
const POSTS_LIST_PREFIX: &str = "posts:list:";
const POST_DETAIL_PREFIX: &str = "post:detail:";
const CATEGORIES_PREFIX: &str = "categories:";
const TAGS_PREFIX: &str = "tags:";
const SEARCH_PREFIX: &str = "search:";

/// Gets a cached value or computes and stores it.
pub async fn get_or_set<T>(key: &str, f: impl Future<Output = laravel::Result<T>>) -> laravel::Result<T>
where
    T: serde::Serialize + for<'de> serde::Deserialize<'de>,
{
    // Try to get from cache first.
    if let Ok(Some(cached)) = laravel::cache::get(key).await {
        return Ok(cached);
    }

    // Compute and store.
    let value = f.await?;
    laravel::cache::put(key, &value, cache_ttl()).await?;
    Ok(value)
}

/// Invalidates cache keys matching a pattern.
pub async fn invalidate_pattern(pattern: &str) -> laravel::Result<bool> {
    laravel::cache::forget(pattern).await
}

/// Invalidates all post-related caches.
pub async fn invalidate_post_caches(post_slug: Option<&str>) -> laravel::Result<()> {
    // Invalidate the post list cache.
    invalidate_pattern(&format!("{}*", POSTS_LIST_PREFIX)).await?;

    // Invalidate the specific post detail cache if slug provided.
    if let Some(slug) = post_slug {
        laravel::cache::forget(&format!("{}{}", POST_DETAIL_PREFIX, slug)).await?;
    }

    // Invalidate search caches.
    invalidate_pattern(&format!("{}*", SEARCH_PREFIX)).await?;

    // Invalidate category and tag post lists.
    invalidate_pattern(&format!("{}*", CATEGORIES_PREFIX)).await?;
    invalidate_pattern(&format!("{}*", TAGS_PREFIX)).await?;

    Ok(())
}

/// Invalidates category caches.
pub async fn invalidate_category_caches() -> laravel::Result<()> {
    invalidate_pattern(&format!("{}*", CATEGORIES_PREFIX)).await?;
    invalidate_pattern(&format!("{}*", POSTS_LIST_PREFIX)).await?;
    Ok(())
}

/// Invalidates tag caches.
pub async fn invalidate_tag_caches() -> laravel::Result<()> {
    invalidate_pattern(&format!("{}*", TAGS_PREFIX)).await?;
    invalidate_pattern(&format!("{}*", POSTS_LIST_PREFIX)).await?;
    Ok(())
}

/// Invalidates media caches.
pub async fn invalidate_media_caches() -> laravel::Result<()> {
    invalidate_pattern(&format!("{}*", POSTS_LIST_PREFIX)).await?;
    Ok(())
}

/// Builds a cache key for a paginated post list with filters.
pub fn posts_list_key(filters: &crate::http::handlers::public::posts::PostFilters) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let mut hasher = DefaultHasher::new();
    filters.page.hash(&mut hasher);
    filters.per_page.hash(&mut hasher);
    filters.search.hash(&mut hasher);
    filters.category.hash(&mut hasher);
    filters.tag.hash(&mut hasher);
    filters.author.hash(&mut hasher);
    format!("{}{:x}", POSTS_LIST_PREFIX, hasher.finish())
}

/// Builds a cache key for a single post detail.
pub fn post_detail_key(slug: &str) -> String {
    format!("{}{}", POST_DETAIL_PREFIX, slug)
}

/// Builds a cache key for search results.
pub fn search_key(query: &str, page: u32, per_page: u32) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let mut hasher = DefaultHasher::new();
    query.hash(&mut hasher);
    page.hash(&mut hasher);
    per_page.hash(&mut hasher);
    format!("{}{:x}", SEARCH_PREFIX, hasher.finish())
}