use laravel::http::Json;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::models::Post;

#[laravel::query]
pub struct SearchQuery {
    pub q: String,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
    #[default = 12]
    #[validate(min_value(1), max_value(50))]
    pub per_page: u32,
}

pub async fn search(Query(query): Query<SearchQuery>) -> laravel::Result<Json<serde_json::Value>> {
    let paginator: Paginator<Post> = Post::search(&query.q)
        .filter(Post::status.eq("published"))
        .filter(Post::published_at.le(laravel::now()))
        .order_by(Post::published_at.desc())
        .with(Post::user)
        .with(Post::category)
        .with(Post::tags)
        .paginate(query.per_page as u64)
        .await?;

    Ok(Json(json!({
        "data": paginator.items(),
        "meta": {
            "current_page": paginator.current_page(),
            "per_page": paginator.per_page(),
            "total": paginator.total(),
            "last_page": paginator.last_page(),
        }
    })))
}