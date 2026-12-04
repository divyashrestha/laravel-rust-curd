use laravel::auth::Authenticated;
use laravel::http::Json;
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{AdminPolicy, User};

pub mod posts;
pub mod categories;
pub mod tags;
pub mod media;
pub mod comments;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateRole {
    #[validate(required, min_value(1), max_value(4))]
    pub role_id: u64,
}

pub async fn index(
    user: Authenticated<User>,
) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(AdminPolicy::manage_users, ()).await?;

    let users = User::query().order_by(User::id.desc()).get().await?;

    Ok(Json(json!({ "data": users })))
}

pub async fn show(
    user: Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(AdminPolicy::manage_users, ()).await?;

    let target = User::find(id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    Ok(Json(json!({ "data": target })))
}

pub async fn update_role(
    user: Authenticated<User>,
    Params(id): Params<u64>,
    Valid(input): Valid<UpdateRole>,
) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(AdminPolicy::assign_roles, ()).await?;

    let mut target = User::find(id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let updated = update!(target { role_id: Some(input.role_id) }).await?;

    Ok(Json(json!({ "data": updated })))
}

pub async fn destroy(
    user: Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(AdminPolicy::manage_users, ()).await?;

    if user.id == id {
        return Err(laravel::Error::msg("You cannot delete your own account."));
    }

    let target = User::find(id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    target.delete().await?;

    Ok(Json(json!({ "deleted": true })))
}