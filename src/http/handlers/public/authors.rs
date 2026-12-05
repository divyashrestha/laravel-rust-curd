use laravel::http::Json;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Post, User};

pub async fn show(Params(slug): Params<String>) -> laravel::Result<Json<serde_json::Value>> {
    // For now, slug is the user's email or name - we'll use the name as slug
    let user = User::query()
        .filter(User::name.eq(slug))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let posts = Post::query()
        .filter(Post::status.eq("published"))
        .filter(Post::published_at.le(laravel::now()))
        .filter(Post::user_id.eq(user.id))
        .order_by(Post::published_at.desc())
        .with(Post::user)
        .with(Post::category)
        .with(Post::tags)
        .get()
        .await?;

    Ok(Json(json!({
        "data": {
            "user": user,
            "posts": posts,
        }
    })))
}
