use laravel::auth::Authenticated;
use laravel::http::{Json, UploadedFile};
use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Media, MediaPolicy, User};
use crate::services::cache::invalidate_media_caches;
use crate::services::media::generate_variants;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreMedia {
    #[validate(required, image, max_kilobytes(5120))]
    pub file: UploadedFile,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(MediaPolicy::upload, ()).await?;

    let media = Media::query().order_by(Media::id.desc()).get().await?;

    Ok(Json(json!({ "data": media })))
}

pub async fn show(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Json<serde_json::Value>> {
    let media = Media::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    user.authorize(MediaPolicy::view, &media).await?;

    Ok(Json(json!({ "data": media })))
}

pub async fn store(
    user: Authenticated<User>,
    Valid(form): Valid<StoreMedia>,
) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(MediaPolicy::upload, ()).await?;

    let file = form.file;
    let filename = file.client_name();
    let content_type = file.content_type().unwrap_or("application/octet-stream").to_string();

    // Generate WebP variants.
    let file_bytes = file
        .bytes()
        .await
        .map_err(|e| laravel::Error::msg(format!("Failed to read file: {e}")))?;
    let (_processed_data, variants) = generate_variants(&file_bytes)?;

    // Store the original file to the media disk.
    let path = format!("uploads/{}/{}", user.id, filename);
    let stored_path = file
        .store(&path)
        .disk("media")
        .await
        .map_err(|e| laravel::Error::msg(format!("Failed to upload file: {e}")))?;

    let media = create!(Media {
        uuid: laravel::str::uuid7(),
        user_id: user.id,
        disk: "media".to_string(),
        path: stored_path,
        original_name: filename.to_string(),
        mime: content_type,
        size: file.size(),
        width: None, // TODO: populate from image
        height: None,
        variants: Some(variants),
    })
    .await?;

    // Invalidate media caches.
    invalidate_media_caches().await?;

    Ok(Json(json!({ "data": media })))
}

pub async fn destroy(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Json<serde_json::Value>> {
    let media = Media::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    user.authorize(MediaPolicy::delete, &media).await?;

    let disk = laravel::storage::disk(&media.disk)?;
    disk.delete(&media.path)
        .await
        .map_err(|e| laravel::Error::msg(format!("Failed to delete file: {e}")))?;

    media.delete().await?;

    // Invalidate media caches.
    invalidate_media_caches().await?;

    Ok(Json(json!({ "deleted": true })))
}
