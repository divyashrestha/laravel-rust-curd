use laravel::http::Json;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::models::Post;
use crate::services::cache::{posts_list_key, post_detail_key, get_or_set};

#[laravel::query]
pub struct PostFilters {
    pub search: Option<String>,
    pub category: Option<String>,
    pub tag: Option<String>,
    pub author: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
    #[default = 12]
    #[validate(min_value(1), max_value(50))]
    pub per_page: u32,
}

pub async fn list(Query(filters): Query<PostFilters>) -> laravel::Result<Json<serde_json::Value>> {
    let key = posts_list_key(&filters);

    let result = get_or_set(&key, async {
        let mut query = Post::query()
            .filter(Post::status.eq("published"))
            .filter(Post::published_at.le(laravel::now()))
            .order_by(Post::published_at.desc())
            .with(Post::user)
            .with(Post::category)
            .with(Post::tags);

        if let Some(search) = &filters.search {
            query = query.filter(Post::title.like(format!("%{search}%")));
        }
        if let Some(category) = &filters.category {
            query = query.filter(laravel::db::exists(
                laravel::db::table("categories")
                    .filter(laravel::db::col("categories.id").eq(laravel::db::col("posts.category_id")))
                    .filter(laravel::db::col("categories.slug").eq(category.clone())),
            ));
        }
        if let Some(tag) = &filters.tag {
            query = query.filter(laravel::db::exists(
                laravel::db::table("post_tag")
                    .filter(laravel::db::col("post_tag.post_id").eq(laravel::db::col("posts.id")))
                    .filter(laravel::db::exists(
                        laravel::db::table("tags")
                            .filter(laravel::db::col("tags.id").eq(laravel::db::col("post_tag.tag_id")))
                            .filter(laravel::db::col("tags.slug").eq(tag.clone())),
                    )),
            ));
        }
        if let Some(author) = &filters.author {
            query = query.filter(laravel::db::exists(
                laravel::db::table("users")
                    .filter(laravel::db::col("users.id").eq(laravel::db::col("posts.user_id")))
                    .filter(laravel::db::col("users.name").eq(author.clone())),
            ));
        }

        let paginator: Paginator<Post> = query.paginate(filters.per_page as u64).await?;

        Ok(json!({
            "data": paginator.items(),
            "meta": {
                "current_page": paginator.current_page(),
                "per_page": paginator.per_page(),
                "total": paginator.total(),
                "last_page": paginator.last_page(),
            }
        }))
    }).await?;

    Ok(Json(result))
}

pub async fn show(Params(slug): Params<String>) -> laravel::Result<Json<serde_json::Value>> {
    let key = crate::services::cache::post_detail_key(&slug);

    let post = get_or_set(&key, async {
        let post = Post::query()
            .filter(Post::slug.eq(slug))
            .filter(Post::status.eq("published"))
            .filter(Post::published_at.le(laravel::now()))
            .with(Post::user)
            .with(Post::category)
            .with(Post::tags)
            .first()
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        Ok(json!({ "data": post }))
    }).await?;

    Ok(Json(post))
}