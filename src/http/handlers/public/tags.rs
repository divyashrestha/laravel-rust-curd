use laravel::http::Json;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Post, Tag};

pub async fn list() -> laravel::Result<Json<serde_json::Value>> {
    let tags = Tag::query().order_by(Tag::name.asc()).get().await?;

    Ok(Json(json!({ "data": tags })))
}

pub async fn posts(Params(slug): Params<String>) -> laravel::Result<Json<serde_json::Value>> {
    let tag = Tag::query()
        .filter(Tag::slug.eq(slug))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let posts = tag
        .posts()
        .query()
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
