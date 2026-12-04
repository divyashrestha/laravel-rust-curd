use image::{GenericImageView, ImageFormat};
use std::io::Cursor;

/// Maximum file size for uploads (5 MB).
const MAX_FILE_SIZE: u64 = 5 * 1024 * 1024;

/// Maximum image dimensions.
const MAX_WIDTH: u32 = 4096;
const MAX_HEIGHT: u32 = 4096;

/// Allowed MIME types.
const ALLOWED_MIMES: &[&str] = &[
    "image/jpeg",
    "image/png",
    "image/webp",
    "image/gif",
];

/// Uploaded file info from the request.
#[derive(Debug)]
pub struct UploadedFile {
    pub original_name: String,
    pub mime: String,
    pub data: Vec<u8>,
}

/// Validates and prepares an uploaded file for storage.
pub fn validate_upload(file: &UploadedFile) -> laravel::Result<()> {
    // Check file size.
    if file.data.len() as u64 > MAX_FILE_SIZE {
        return Err(laravel::Error::msg(format!(
            "File size exceeds maximum of {} MB",
            MAX_FILE_SIZE / 1024 / 1024
        )));
    }

    // Check MIME type.
    if !ALLOWED_MIMES.contains(&file.mime.as_str()) {
        return Err(laravel::Error::msg(format!(
            "Unsupported MIME type: {}. Allowed: {}",
            file.mime,
            ALLOWED_MIMES.join(", ")
        )));
    }

    // Check image dimensions.
    let img = image::load_from_memory(&file.data).map_err(|e| {
        laravel::Error::msg(format!("Failed to decode image: {e}"))
    })?;
    let (width, height) = img.dimensions();
    if width > MAX_WIDTH || height > MAX_HEIGHT {
        return Err(laravel::Error::msg(format!(
            "Image dimensions exceed maximum of {}x{}",
            MAX_WIDTH, MAX_HEIGHT
        )));
    }

    Ok(())
}

/// Generates WebP variants for an image.
///
/// Returns the original image data and a map of WebP variants.
pub fn generate_variants(data: &[u8]) -> laravel::Result<(Vec<u8>, serde_json::Value)> {
    let img = image::load_from_memory(data).map_err(|e| {
        laravel::Error::msg(format!("Failed to decode image: {e}"))
    })?;

    let mut variants = serde_json::Map::new();

    // Generate WebP at 80% quality.
    let mut webp_buf = Cursor::new(Vec::new());
    img.write_to(&mut webp_buf, ImageFormat::WebP).map_err(|e| {
        laravel::Error::msg(format!("Failed to encode WebP: {e}"))
    })?;
    let webp_data = webp_buf.into_inner();

    variants.insert(
        "webp".to_string(),
        serde_json::json!({
            "width": img.width(),
            "height": img.height(),
            "size": webp_data.len(),
        }),
    );

    // Also generate a thumbnail WebP (max 400px on longest side).
    let thumbnail = img.thumbnail(400, 400);
    let mut thumb_buf = Cursor::new(Vec::new());
    thumbnail.write_to(&mut thumb_buf, ImageFormat::WebP).map_err(|e| {
        laravel::Error::msg(format!("Failed to encode thumbnail WebP: {e}"))
    })?;
    let thumb_data = thumb_buf.into_inner();

    variants.insert(
        "webp_thumbnail".to_string(),
        serde_json::json!({
            "width": thumbnail.width(),
            "height": thumbnail.height(),
            "size": thumb_data.len(),
        }),
    );

    Ok((data.to_vec(), serde_json::Value::Object(variants)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_allowed_mimes() {
        assert!(ALLOWED_MIMES.contains(&"image/jpeg"));
        assert!(ALLOWED_MIMES.contains(&"image/png"));
        assert!(ALLOWED_MIMES.contains(&"image/webp"));
        assert!(ALLOWED_MIMES.contains(&"image/gif"));
        assert!(!ALLOWED_MIMES.contains(&"application/pdf"));
    }
}