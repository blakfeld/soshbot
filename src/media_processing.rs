use anyhow::{Error, Result};
use image::ImageFormat;
use std::path::Path;
use tokio::fs;
use sha2::{Sha256, Digest};

/// Calculate SHA256 hash of file data
pub fn calculate_file_hash(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

/// Process uploaded image: generate thumbnail and extract metadata
pub async fn process_image(
    file_path: &Path,
    thumbnail_dir: &Path,
) -> Result<(u32, u32, Option<String>)> {
    // Read image using tokio::fs
    let file_data = fs::read(file_path).await?;
    
    // Decode image
    let img = image::load_from_memory(&file_data)?;
    let width = img.width();
    let height = img.height();
    
    // Generate thumbnail (max 300x300, maintaining aspect ratio)
    let thumbnail = img.thumbnail(300, 300);
    
    // Save thumbnail
    let thumbnail_filename = format!("thumb_{}", file_path.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("thumb.jpg"));
    let thumbnail_path = thumbnail_dir.join(&thumbnail_filename);
    
    // Ensure thumbnail directory exists
    if let Some(parent) = thumbnail_path.parent() {
        fs::create_dir_all(parent).await?;
    }
    
    // Determine format from extension
    let format = thumbnail_path.extension()
        .and_then(|ext| ext.to_str())
        .and_then(|ext| match ext.to_lowercase().as_str() {
            "jpg" | "jpeg" => Some(ImageFormat::Jpeg),
            "png" => Some(ImageFormat::Png),
            "gif" => Some(ImageFormat::Gif),
            "webp" => Some(ImageFormat::WebP),
            _ => Some(ImageFormat::Jpeg), // Default to JPEG
        })
        .unwrap_or(ImageFormat::Jpeg);
    
    thumbnail.save_with_format(&thumbnail_path, format)?;
    
    let thumbnail_url = format!("/static/uploads/thumbnails/{}", thumbnail_filename);
    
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

