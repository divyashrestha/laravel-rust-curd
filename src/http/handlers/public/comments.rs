use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::model::create;
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::models::{Comment, CommentPolicy, Post, User};

#[laravel::input]
#[validate(anyone)]
pub struct StoreComment {
    #[validate(required, max_length(5000))]
    pub body: String,
    pub parent_comment_id: Option<u64>,
}

pub async fn store(
    user: Authenticated<User>,
    Params(slug): Params<String>,
    Valid(form): Valid<StoreComment>,
) -> laravel::Result<Json<serde_json::Value>> {
    // User must be authenticated and email verified
    user.authorize(CommentPolicy::create, ()).await?;

    let post = Post::query()
        .filter(Post::slug.eq(slug))
        .filter(Post::status.eq("published"))
        .filter(Post::published_at.le(laravel::now()))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    // Check if parent comment exists and belongs to same post
    if let Some(parent_id) = form.parent_comment_id {
        let parent = Comment::find(parent_id).await?.ok_or_else(|| laravel::abort(404))?;
        if parent.post_id != post.id {
            return Err(laravel::Error::msg("Parent comment does not belong to this post"));
        }
    }

    let comment = create!(Comment {
        uuid: laravel::str::uuid7(),
        post_id: post.id,
        user_id: user.id,
        parent_comment_id: form.parent_comment_id,
        body: form.body,
        status: "pending",
    })
    .await?;

    Ok(Json(json!({ "data": comment })))
}

pub async fn index(
    Params(slug): Params<String>,
) -> laravel::Result<Json<serde_json::Value>> {
    let post = Post::query()
        .filter(Post::slug.eq(slug))
        .filter(Post::status.eq("published"))
        .filter(Post::published_at.le(laravel::now()))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    // Return all approved top-level comments with all their replies
    // Frontend can filter approved replies if needed
    let comments = Comment::query()
        .filter(Comment::post_id.eq(post.id))
        .filter(Comment::parent_comment_id.is_null())
        .filter(Comment::status.eq("approved"))
        .order_by(Comment::created_at.asc())
        .with((Comment::user, Comment::replies))
        .get()
        .await?;

    Ok(Json(json!({ "data": comments })))
}

pub async fn show(
    Params((slug, id)): Params<(String, u64)>,
) -> laravel::Result<Json<serde_json::Value>> {
    let post = Post::query()
        .filter(Post::slug.eq(slug))
        .filter(Post::status.eq("published"))
        .filter(Post::published_at.le(laravel::now()))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let comment = Comment::query()
        .filter(Comment::id.eq(id))
        .filter(Comment::post_id.eq(post.id))
        .with(Comment::user)
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    Ok(Json(json!({ "data": comment })))
}