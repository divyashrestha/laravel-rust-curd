use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Tag, TagPolicy, User};
use crate::services::cache::invalidate_tag_caches;

#[laravel::input(fills = Tag)]
#[validate(authenticated)]
pub struct StoreTag {
    #[validate(required, max_length(100))]
    pub name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateTag {
    #[validate(max_length(100))]
    pub name: Option<String>,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(TagPolicy::manage, ()).await?;

    let tags = Tag::query().order_by(Tag::id.desc()).get().await?;

    Ok(Json(json!({ "data": tags })))
}

pub async fn show(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(TagPolicy::manage, ()).await?;

    let tag = Tag::find(id).await?.ok_or_else(|| laravel::abort(404))?;

    Ok(Json(json!({ "data": tag })))
}

pub async fn store(
    user: Authenticated<User>,
    Valid(form): Valid<StoreTag>,
) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(TagPolicy::manage, ()).await?;

    let slug = form.name.slug();
    let tag = create!(Tag {
        uuid: laravel::str::uuid7(),
        name: form.name,
        slug,
    })
    .await?;

    // Invalidate tag caches.
    invalidate_tag_caches().await?;

    Ok(Json(json!({ "data": tag })))
}

pub async fn update_tag(
    user: Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<UpdateTag>,
) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(TagPolicy::manage, ()).await?;

    let mut tag = Tag::find(id).await?.ok_or_else(|| laravel::abort(404))?;

    if let Some(name) = &form.name {
        update!(tag {
            name: name.clone(),
            slug: name.slug()
        })
        .await?;
    }

    // Invalidate tag caches.
    invalidate_tag_caches().await?;

    let tag = Tag::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    Ok(Json(json!({ "data": tag })))
}

pub async fn destroy(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(TagPolicy::manage, ()).await?;

    let tag = Tag::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    tag.delete().await?;

    // Invalidate tag caches.
    invalidate_tag_caches().await?;

    Ok(Json(json!({ "deleted": true })))
}
