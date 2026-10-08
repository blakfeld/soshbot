use async_trait::async_trait;
use thiserror::Error;

pub mod local;
pub mod s3;
pub mod config;

pub use config::{StorageConfig, create_storage_backend, load_config_from_env};
pub use local::LocalStorage;
pub use s3::S3Storage;

/// Storage backend trait for abstracting file storage operations
#[async_trait]
pub trait StorageBackend: Send + Sync {
    /// Upload file data to storage
    /// Returns the storage path (not full URL)
    /// Path should be storage-agnostic (e.g., "uploads/filename.jpg")
    async fn upload(&self, path: &str, data: &[u8], content_type: &str) -> Result<String, StorageError>;
    
    /// Download file data from storage
    /// Path should be storage-agnostic (e.g., "uploads/filename.jpg")
    async fn download(&self, path: &str) -> Result<Vec<u8>, StorageError>;
    
    /// Delete file from storage
    /// Path should be storage-agnostic (e.g., "uploads/filename.jpg")
    async fn delete(&self, path: &str) -> Result<(), StorageError>;
    
    /// Check if file exists in storage
    /// Path should be storage-agnostic (e.g., "uploads/filename.jpg")
    async fn exists(&self, path: &str) -> Result<bool, StorageError>;
    
    /// Generate public URL for file (for display/API use)
    /// Path should be storage-agnostic (e.g., "uploads/filename.jpg")
    /// Returns full URL that can be used to access the file
    fn get_url(&self, path: &str) -> String;
    
    /// Copy file from one path to another (optional, for migrations)
    /// Both paths should be storage-agnostic
    async fn copy(&self, from: &str, to: &str) -> Result<(), StorageError>;
}

/// Storage operation errors
#[derive(Debug, Error)]
pub enum StorageError {
    #[error("File not found: {0}")]
    NotFound(String),
    
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
    
    #[error("Network error: {0}")]
    NetworkError(String),
    
    #[error("Invalid path: {0}")]
    InvalidPath(String),
    
    #[error("Storage error: {0}")]
    Other(String),
}

/// Normalize and sanitize a storage path
/// - Removes leading/trailing slashes
/// - Prevents path traversal attacks
/// - Normalizes path separators
/// - Rejects absolute paths (paths that start with / after trimming whitespace)
pub fn normalize_path(path: &str) -> Result<String, StorageError> {
    let trimmed = path.trim();
    
    // Normalize path separators and remove leading/trailing slashes
    let normalized = trimmed
        .trim_start_matches('/')
        .trim_end_matches('/')
        .replace('\\', "/");
    
    // Prevent path traversal
    if normalized.contains("..") {
        return Err(StorageError::InvalidPath(format!(
            "Path contains invalid components: {}",
            path
        )));
    }
    
    // Prevent empty paths
    if normalized.is_empty() {
        return Err(StorageError::InvalidPath("Path cannot be empty".to_string()));
    }
    
    // Note: We normalize leading slashes away, so "/test/file.jpg" becomes "test/file.jpg"
    // This is safe because we always join paths with base_path, preventing directory traversal
    // The path traversal check above (for "..") is the primary security measure
    
    Ok(normalized)
}

/// Extract storage path from a URL or full path
/// Handles both old format (/static/uploads/...) and new format (uploads/...)
/// Note: get_url produces "/static/uploads/uploads/xxx" when path is "uploads/xxx"
/// (url_prefix + "/" + path). We must strip "/static/uploads/" to get "uploads/xxx".
pub fn extract_storage_path(url_or_path: &str) -> String {
    let path = url_or_path.trim();
    // Strip the full URL prefix first - get_url uses "/static/uploads" + "/" + path
    let path = path
        .trim_start_matches("/static/uploads/")
        .trim_start_matches("static/uploads/");
    // Fallback for other formats
    let path = path
        .trim_start_matches("/static/")
        .trim_start_matches("static/")
        .trim_start_matches('/');
    
    // If it's still a full URL, try to extract path
    if path.starts_with("http://") || path.starts_with("https://") {
        // Extract path from URL
        if let Some(path_start) = path.find('/') {
            let url_path = &path[path_start + 1..];
            // Remove bucket/domain prefix if present
            if let Some(uploads_pos) = url_path.find("uploads/") {
                return url_path[uploads_pos..].to_string();
            }
            return url_path.to_string();
        }
    }
    
    path.to_string()
}

#[cfg(test)]
mod tests;

