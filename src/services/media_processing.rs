use anyhow::{Error, Result};
use image::ImageFormat;
use std::path::Path;
use sha2::{Sha256, Digest};
use crate::services::file_storage::StorageBackend;
use std::sync::Arc;

/// Calculate SHA256 hash of file data
pub fn calculate_file_hash(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

/// Process uploaded image: generate thumbnail and extract metadata
pub async fn process_image(
    storage_path: &str,
    storage: Arc<dyn StorageBackend>,
) -> Result<(u32, u32, Option<String>)> {
    // Read image from storage
    let file_data = storage.download(storage_path).await
        .map_err(|e| Error::msg(format!("Failed to download image from storage: {}", e)))?;
    
    // Decode image
    let img = image::load_from_memory(&file_data)?;
    let width = img.width();
    let height = img.height();
    
    // Generate thumbnail (max 300x300, maintaining aspect ratio)
    let thumbnail = img.thumbnail(300, 300);
    
    // Convert thumbnail to bytes
    let mut thumbnail_bytes = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut thumbnail_bytes);
    
    // Determine format from original file extension
    let format = Path::new(storage_path)
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| match ext.to_lowercase().as_str() {
            "jpg" | "jpeg" => ImageFormat::Jpeg,
            "png" => ImageFormat::Png,
            "gif" => ImageFormat::Gif,
            "webp" => ImageFormat::WebP,
            _ => ImageFormat::Jpeg, // Default to JPEG
        })
        .unwrap_or(ImageFormat::Jpeg);
    
    thumbnail.write_to(&mut cursor, format)?;
    
    // Generate thumbnail storage path
    let thumbnail_filename = format!("thumb_{}", Path::new(storage_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("thumb.jpg"));
    let thumbnail_storage_path = format!("thumbnails/{}", thumbnail_filename);
    
    // Upload thumbnail to storage
    storage.upload(&thumbnail_storage_path, &thumbnail_bytes, "image/jpeg").await
        .map_err(|e| Error::msg(format!("Failed to upload thumbnail to storage: {}", e)))?;
    
    // Generate thumbnail URL
    let thumbnail_url = storage.get_url(&thumbnail_storage_path);
    
    Ok((width, height, Some(thumbnail_url)))
}

/// Extract MIME type from file extension
pub fn get_mime_type_from_filename(filename: &str) -> String {
    let ext = Path::new(filename)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    
    match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg".to_string(),
        "png" => "image/png".to_string(),
        "gif" => "image/gif".to_string(),
        "webp" => "image/webp".to_string(),
        "mp4" => "video/mp4".to_string(),
        "mov" => "video/quicktime".to_string(),
        "avi" => "video/x-msvideo".to_string(),
        "webm" => "video/webm".to_string(),
        _ => "application/octet-stream".to_string(),
    }
}

/// Determine if file is an image
pub fn is_image(mime_type: &str) -> bool {
    mime_type.starts_with("image/")
}

/// Determine if file is a video
pub fn is_video(mime_type: &str) -> bool {
    mime_type.starts_with("video/")
}

/// Validate file size (max 100MB)
pub fn validate_file_size(size: u64) -> Result<()> {
    const MAX_SIZE: u64 = 100 * 1024 * 1024; // 100MB
    if size > MAX_SIZE {
        return Err(Error::msg(format!("File size {} exceeds maximum of {} bytes", size, MAX_SIZE)));
    }
    Ok(())
}

/// Validate file type
pub fn validate_file_type(mime_type: &str) -> Result<()> {
    if !is_image(mime_type) && !is_video(mime_type) {
        return Err(Error::msg(format!("Unsupported file type: {}", mime_type)));
    }
    Ok(())
}

