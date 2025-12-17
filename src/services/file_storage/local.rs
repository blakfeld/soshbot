use super::{StorageBackend, StorageError, normalize_path};
use std::path::{Path, PathBuf};
use tokio::fs;

/// Local filesystem storage backend
/// Stores files in a local directory (default: static/uploads/)
pub struct LocalStorage {
    /// Base directory for file storage
    base_path: PathBuf,
    /// URL prefix for generating public URLs (default: /static/uploads/)
    url_prefix: String,
}

impl LocalStorage {
    /// Create a new LocalStorage instance
    pub fn new(base_path: impl AsRef<Path>, url_prefix: String) -> Self {
        Self {
            base_path: base_path.as_ref().to_path_buf(),
            url_prefix: url_prefix.trim_end_matches('/').to_string(),
        }
    }
    
    /// Get the full filesystem path for a storage path
    fn get_full_path(&self, storage_path: &str) -> Result<PathBuf, StorageError> {
        let normalized = normalize_path(storage_path)?;
        Ok(self.base_path.join(&normalized))
    }
    
    /// Ensure the directory for a file exists
    async fn ensure_directory(&self, file_path: &Path) -> Result<(), StorageError> {
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent)
                .await
                .map_err(|e| StorageError::Other(format!("Failed to create directory: {}", e)))?;
        }
        Ok(())
    }
}

#[async_trait::async_trait]
impl StorageBackend for LocalStorage {
    async fn upload(&self, path: &str, data: &[u8], _content_type: &str) -> Result<String, StorageError> {
        let normalized = normalize_path(path)?;
        let full_path = self.get_full_path(&normalized)?;
        
        // Ensure directory exists
        self.ensure_directory(&full_path).await?;
        
        // Write file
        fs::write(&full_path, data)
            .await
            .map_err(|e| StorageError::Other(format!("Failed to write file: {}", e)))?;
        
        Ok(normalized)
    }
    
    async fn download(&self, path: &str) -> Result<Vec<u8>, StorageError> {
        let normalized = normalize_path(path)?;
        let full_path = self.get_full_path(&normalized)?;
        
        fs::read(&full_path)
            .await
            .map_err(|e| {
                if e.kind() == std::io::ErrorKind::NotFound {
                    StorageError::NotFound(format!("File not found: {}", path))
                } else {
                    StorageError::Other(format!("Failed to read file: {}", e))
                }
            })
    }
    
    async fn delete(&self, path: &str) -> Result<(), StorageError> {
        let normalized = normalize_path(path)?;
        let full_path = self.get_full_path(&normalized)?;
        
        fs::remove_file(&full_path)
            .await
            .map_err(|e| {
                if e.kind() == std::io::ErrorKind::NotFound {
                    StorageError::NotFound(format!("File not found: {}", path))
                } else {
                    StorageError::Other(format!("Failed to delete file: {}", e))
                }
            })
    }
    
    async fn exists(&self, path: &str) -> Result<bool, StorageError> {
        let normalized = normalize_path(path)?;
        let full_path = self.get_full_path(&normalized)?;
        
        match fs::metadata(&full_path).await {
            Ok(metadata) => Ok(metadata.is_file()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(StorageError::Other(format!("Failed to check file existence: {}", e))),
        }
    }
    
    fn get_url(&self, path: &str) -> String {
        let normalized = match normalize_path(path) {
            Ok(p) => p,
            Err(_) => {
                // If normalization fails, try to extract path anyway
                super::extract_storage_path(path)
            }
        };
        
        format!("{}/{}", self.url_prefix, normalized)
    }
    
    async fn copy(&self, from: &str, to: &str) -> Result<(), StorageError> {
        let from_normalized = normalize_path(from)?;
        let to_normalized = normalize_path(to)?;
        
        let from_path = self.get_full_path(&from_normalized)?;
        let to_path = self.get_full_path(&to_normalized)?;
        
        // Ensure destination directory exists
        self.ensure_directory(&to_path).await?;
        
        // Copy file
        fs::copy(&from_path, &to_path)
            .await
            .map_err(|e| StorageError::Other(format!("Failed to copy file: {}", e)))?;
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_upload_and_download() {
        let temp_dir = TempDir::new().unwrap();
        let storage = LocalStorage::new(
            temp_dir.path(),
            "/static/uploads".to_string(),
        );
        
        let path = "test/file.txt";
        let data = b"Hello, World!";
        
        // Upload
        let stored_path = storage.upload(path, data, "text/plain").await.unwrap();
        assert_eq!(stored_path, "test/file.txt");
        
        // Download
        let downloaded = storage.download(&stored_path).await.unwrap();
        assert_eq!(downloaded, data);
    }
    
    #[tokio::test]
    async fn test_delete() {
        let temp_dir = TempDir::new().unwrap();
        let storage = LocalStorage::new(
            temp_dir.path(),
            "/static/uploads".to_string(),
        );
        
        let path = "test/file.txt";
        let data = b"Hello, World!";
        
        // Upload
        storage.upload(path, data, "text/plain").await.unwrap();
        
        // Verify exists
        assert!(storage.exists(path).await.unwrap());
        
        // Delete
        storage.delete(path).await.unwrap();
        
        // Verify deleted
        assert!(!storage.exists(path).await.unwrap());
    }
    
    #[tokio::test]
    async fn test_get_url() {
        let temp_dir = TempDir::new().unwrap();
        let storage = LocalStorage::new(
            temp_dir.path(),
            "/static/uploads".to_string(),
        );
        
        let url = storage.get_url("test/file.jpg");
        assert_eq!(url, "/static/uploads/test/file.jpg");
    }
    
    #[tokio::test]
    async fn test_path_normalization() {
        let temp_dir = TempDir::new().unwrap();
        let storage = LocalStorage::new(
            temp_dir.path(),
            "/static/uploads".to_string(),
        );
        
        // Test with leading/trailing slashes
        let path1 = "/test/file.jpg";
        let path2 = "test/file.jpg/";
        let path3 = "test/file.jpg";
        
        let url1 = storage.get_url(path1);
        let url2 = storage.get_url(path2);
        let url3 = storage.get_url(path3);
        
        // All should normalize to the same URL
        assert_eq!(url1, url2);
        assert_eq!(url2, url3);
    }
    
    #[tokio::test]
    async fn test_path_traversal_prevention() {
        let temp_dir = TempDir::new().unwrap();
        let storage = LocalStorage::new(
            temp_dir.path(),
            "/static/uploads".to_string(),
        );
        
        // Should reject paths with ..
        let result = storage.upload("../../etc/passwd", b"data", "text/plain").await;
        assert!(result.is_err());
        
        // Should reject paths with .. even after normalization
        let result = storage.upload("test/../etc/passwd", b"data", "text/plain").await;
        assert!(result.is_err());
        
        // Leading slashes are normalized away, but path traversal is still prevented
        // This tests that even with a leading slash, .. is caught
        let result = storage.upload("/test/../etc/passwd", b"data", "text/plain").await;
        assert!(result.is_err());
    }
}

