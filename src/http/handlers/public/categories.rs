use laravel::http::Json;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Category, Post};

pub async fn list() -> laravel::Result<Json<serde_json::Value>> {
    let categories = Category::query().order_by(Category::name.asc()).get().await?;

    Ok(Json(json!({ "data": categories })))
}

pub async fn posts(Params(slug): Params<String>) -> laravel::Result<Json<serde_json::Value>> {
    let category = Category::query()
        .filter(Category::slug.eq(slug))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let posts = category
        .posts()
        .filter(Post::status.eq("published"))
        .filter(Post::published_at.le(laravel::now()))
        .order_by(Post::published_at.desc())
        .with(Post::user)
        .with(Post::category)
        .with(Post::tags)
        .get()
        .await?;

    Ok(Json(json!({ "data": posts })))
}
