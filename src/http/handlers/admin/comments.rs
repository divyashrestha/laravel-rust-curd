use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Comment, CommentPolicy, User};

pub async fn index(user: Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    // Just check that user can manage comments (is admin/editor)
    // Use a simpler approach - check policy directly
    user.authorize(
        CommentPolicy::approve,
        &Comment {
            id: 0,
            uuid: laravel::str::Uuid::nil(),
            post_id: 0,
            user_id: 0,
            parent_comment_id: None,
            body: String::new(),
            status: String::new(),
            created_at: laravel::time::Timestamp::now(),
            updated_at: laravel::time::Timestamp::now(),
            deleted_at: None,
            post: laravel::model::BelongsTo::default(),
            user: laravel::model::BelongsTo::default(),
            parent: laravel::model::BelongsTo::default(),
            replies: laravel::model::HasMany::default(),
            __connection: laravel::model::__Connection::default(),
        },
    )
    .await?;

    let comments = Comment::query()
        .order_by(Comment::id.desc())
        .with(Comment::user)
        .with(Comment::post)
        .get()
        .await?;

    Ok(Json(json!({ "data": comments })))
}

pub async fn show(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Json<serde_json::Value>> {
    let comment = Comment::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    user.authorize(CommentPolicy::approve, &comment).await?;

    Ok(Json(json!({ "data": comment })))
}

pub async fn approve(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Json<serde_json::Value>> {
    let mut comment = Comment::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    user.authorize(CommentPolicy::approve, &comment).await?;

    update!(comment { status: "approved" }).await?;

    Ok(Json(json!({ "data": comment })))
}

pub async fn reject(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Json<serde_json::Value>> {
    let mut comment = Comment::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    user.authorize(CommentPolicy::approve, &comment).await?;

    update!(comment { status: "rejected" }).await?;

    Ok(Json(json!({ "data": comment })))
}

pub async fn mark_spam(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Json<serde_json::Value>> {
    let mut comment = Comment::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    user.authorize(CommentPolicy::approve, &comment).await?;

    update!(comment { status: "spam" }).await?;

    Ok(Json(json!({ "data": comment })))
}

pub async fn destroy(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Json<serde_json::Value>> {
    let comment = Comment::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    user.authorize(CommentPolicy::approve, &comment).await?;

    comment.delete().await?;

    Ok(Json(json!({ "deleted": true })))
}
