use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Category, CategoryPolicy, User};
use crate::services::cache::invalidate_category_caches;

#[laravel::input(fills = Category)]
#[validate(authenticated)]
pub struct StoreCategory {
    #[validate(required, max_length(255))]
    pub name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateCategory {
    #[validate(max_length(255))]
    pub name: Option<String>,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(CategoryPolicy::manage, ()).await?;

    let categories = Category::query().order_by(Category::id.desc()).get().await?;

    Ok(Json(json!({ "data": categories })))
}

pub async fn show(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(CategoryPolicy::manage, ()).await?;

    let category = Category::find(id).await?.ok_or_else(|| laravel::abort(404))?;

    Ok(Json(json!({ "data": category })))
}

pub async fn store(
    user: Authenticated<User>,
    Valid(form): Valid<StoreCategory>,
) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(CategoryPolicy::manage, ()).await?;

    let slug = form.name.slug();
    let category = create!(Category {
        uuid: laravel::str::uuid7(),
        name: form.name,
        slug,
    })
    .await?;

    // Invalidate category caches.
    invalidate_category_caches().await?;

    Ok(Json(json!({ "data": category })))
}

pub async fn update_category(
    user: Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<UpdateCategory>,
) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(CategoryPolicy::manage, ()).await?;

    let mut category = Category::find(id).await?.ok_or_else(|| laravel::abort(404))?;

    if let Some(name) = &form.name {
        update!(category {
            name: name.clone(),
            slug: name.slug()
        })
        .await?;
    }

    // Invalidate category caches.
    invalidate_category_caches().await?;

    let category = Category::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    Ok(Json(json!({ "data": category })))
}

pub async fn destroy(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(CategoryPolicy::manage, ()).await?;

    let category = Category::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    category.delete().await?;

    // Invalidate category caches.
    invalidate_category_caches().await?;

    Ok(Json(json!({ "deleted": true })))
}
