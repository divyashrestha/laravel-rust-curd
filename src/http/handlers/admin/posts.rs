use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Post, PostPolicy, Tag, User};
use crate::services::cache::invalidate_post_caches;
use crate::services::{markdown, slug};

#[laravel::input]
#[validate(authenticated)]
pub struct StorePost {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(500))]
    pub excerpt: Option<String>,
    #[validate(required)]
    pub markdown_body: String,
    #[validate(exists(crate::models::Category::id))]
    pub category_id: Option<u64>,
    /// `draft` (default), `published`, `scheduled`, or `archived`.
    #[validate(one_of("draft", "published", "scheduled", "archived"))]
    pub status: String,
    /// Required when status is `published` or `scheduled`.
    pub published_at: Option<laravel::time::Timestamp>,
    pub scheduled_at: Option<laravel::time::Timestamp>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePost {
    pub title: Option<String>,
    pub excerpt: Option<String>,
    pub markdown_body: Option<String>,
    pub category_id: Option<u64>,
    pub tag_ids: Option<Vec<u64>>,
    #[validate(one_of("draft", "published", "scheduled", "archived"))]
    pub status: Option<String>,
    pub published_at: Option<laravel::time::Timestamp>,
    pub scheduled_at: Option<laravel::time::Timestamp>,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(PostPolicy::create, ()).await?;

    // Authors see only their own posts; editors and admins see all.
    let mut query = Post::query().order_by(Post::id.desc());
    if user.is_author() && !user.is_editor() && !user.is_admin() {
        query = query.filter(Post::user_id.eq(user.id));
    }
    let posts = query.get().await?;

    Ok(Json(json!({ "data": posts })))
}

pub async fn show(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Json<serde_json::Value>> {
    let post = Post::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    user.authorize(PostPolicy::view, &post).await?;

    Ok(Json(json!({ "data": post })))
}

pub async fn store(
    user: Authenticated<User>,
    Valid(form): Valid<StorePost>,
) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(PostPolicy::create, ()).await?;

    let status = form.status.clone();
    let html_body = markdown::render(&form.markdown_body);
    let reading_time = markdown::reading_time_minutes(&form.markdown_body);
    let slug = slug::unique_for_post(&form.title, None).await;

    let post = create!(Post {
        user_id: user.id,
        uuid: laravel::str::uuid7(),
        title: form.title.clone(),
        slug,
        excerpt: form.excerpt.clone(),
        markdown_body: form.markdown_body.clone(),
        html_body,
        status: &status,
        published_at: form.published_at,
        scheduled_at: form.scheduled_at,
        reading_time_minutes: reading_time,
        view_count: 0,
    })
    .await?;

    // Invalidate post caches.
    invalidate_post_caches(None).await?;

    Ok(Json(json!({ "data": post })))
}

pub async fn update_post(
    user: Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<UpdatePost>,
) -> laravel::Result<Json<serde_json::Value>> {
    let post = Post::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    user.authorize(PostPolicy::update, &post).await?;

    let mut post = post;
    if let Some(title) = &form.title {
        let new_slug = slug::unique_for_post(title, Some(post.id)).await;
        update!(post {
            title: title.clone(),
            slug: new_slug
        })
        .await?;
    }
    if let Some(excerpt) = &form.excerpt {
        update!(post {
            excerpt: excerpt.clone()
        })
        .await?;
    }
    if let Some(body) = &form.markdown_body {
        let html = markdown::render(body);
        let time = markdown::reading_time_minutes(body);
        update!(post {
            markdown_body: body.clone(),
            html_body: html,
            reading_time_minutes: time
        })
        .await?;
    }
    if let Some(category_id) = form.category_id {
        update!(post {
            category_id: Some(category_id)
        })
        .await?;
    }
    if let Some(status) = &form.status {
        update!(post { status: status.clone() }).await?;
    }
    if let Some(published_at) = form.published_at {
        update!(post {
            published_at: Some(published_at)
        })
        .await?;
    }
    if let Some(scheduled_at) = form.scheduled_at {
        update!(post {
            scheduled_at: Some(scheduled_at)
        })
        .await?;
    }

    if let Some(tag_ids) = &form.tag_ids {
        attach_tags(&mut post, tag_ids).await?;
    }

    // Invalidate post caches.
    invalidate_post_caches(Some(&post.slug)).await?;

    let post = Post::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    Ok(Json(json!({ "data": post })))
}

pub async fn destroy(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Json<serde_json::Value>> {
    let post = Post::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    user.authorize(PostPolicy::delete, &post).await?;

    let slug = post.slug.clone();
    post.delete().await?;

    // Invalidate post caches.
    invalidate_post_caches(Some(&slug)).await?;

    Ok(Json(json!({ "deleted": true })))
}

pub async fn publish(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Json<serde_json::Value>> {
    let mut post = Post::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    user.authorize(PostPolicy::publish, &post).await?;

    update!(post {
        status: "published",
        published_at: Some(laravel::now()),
        scheduled_at: None,
    })
    .await?;

    // Invalidate post caches.
    invalidate_post_caches(Some(&post.slug)).await?;

    Ok(Json(json!({ "data": post })))
}

pub async fn archive(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Json<serde_json::Value>> {
    let mut post = Post::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    user.authorize(PostPolicy::publish, &post).await?;

    update!(post { status: "archived" }).await?;

    // Invalidate post caches.
    invalidate_post_caches(Some(&post.slug)).await?;

    Ok(Json(json!({ "data": post })))
}

async fn attach_tags(post: &mut Post, tag_ids: &[u64]) -> laravel::Result<()> {
    let tags: Vec<Tag> = Tag::query().filter(Tag::id.is_in(tag_ids)).get().await?;
    post.tags().sync(&tags).await?;
    Ok(())
}
