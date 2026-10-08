#[cfg(test)]
mod storage_tests {
    use crate::services::file_storage::{StorageBackend, StorageError, LocalStorage, normalize_path, extract_storage_path};
    use tempfile::TempDir;
    use std::sync::Arc;

    #[tokio::test]
    async fn test_local_storage_upload_download() {
        let temp_dir = TempDir::new().unwrap();
        let storage = Arc::new(LocalStorage::new(
            temp_dir.path(),
            "/static/uploads".to_string(),
        ));
        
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
    async fn test_local_storage_delete() {
        let temp_dir = TempDir::new().unwrap();
        let storage = Arc::new(LocalStorage::new(
            temp_dir.path(),
            "/static/uploads".to_string(),
        ));
        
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
    async fn test_local_storage_get_url() {
        let temp_dir = TempDir::new().unwrap();
        let storage = Arc::new(LocalStorage::new(
            temp_dir.path(),
            "/static/uploads".to_string(),
        ));
        
        let url = storage.get_url("test/file.jpg");
        assert_eq!(url, "/static/uploads/test/file.jpg");
    }
    
    #[tokio::test]
    async fn test_local_storage_path_normalization() {
        let temp_dir = TempDir::new().unwrap();
        let storage = Arc::new(LocalStorage::new(
            temp_dir.path(),
            "/static/uploads".to_string(),
        ));
        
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
    async fn test_local_storage_path_traversal_prevention() {
        let temp_dir = TempDir::new().unwrap();
        let storage = Arc::new(LocalStorage::new(
            temp_dir.path(),
            "/static/uploads".to_string(),
        ));
        
        // Should reject paths with ..
        let result = storage.upload("../../etc/passwd", b"data", "text/plain").await;
        assert!(result.is_err());
        match result.unwrap_err() {
            StorageError::InvalidPath(_) => {},
            _ => panic!("Expected InvalidPath error"),
        }
        
        // Should reject absolute paths (after normalization, leading slash is removed, so this becomes "absolute/path" which is valid)
        // Test with a path that would still be invalid after normalization
        let result = storage.upload("absolute/../etc/passwd", b"data", "text/plain").await;
        assert!(result.is_err());
    }
    
    #[tokio::test]
    async fn test_local_storage_copy() {
        let temp_dir = TempDir::new().unwrap();
        let storage = Arc::new(LocalStorage::new(
            temp_dir.path(),
            "/static/uploads".to_string(),
        ));
        
        let from_path = "test/source.txt";
        let to_path = "test/dest.txt";
        let data = b"Source content";
        
        // Upload source file
        storage.upload(from_path, data, "text/plain").await.unwrap();
        
        // Copy
        storage.copy(from_path, to_path).await.unwrap();
        
        // Verify both files exist
        assert!(storage.exists(from_path).await.unwrap());
        assert!(storage.exists(to_path).await.unwrap());
        
        // Verify content
        let copied_data = storage.download(to_path).await.unwrap();
        assert_eq!(copied_data, data);
    }
    
    #[tokio::test]
    async fn test_local_storage_not_found_error() {
        let temp_dir = TempDir::new().unwrap();
        let storage = Arc::new(LocalStorage::new(
            temp_dir.path(),
            "/static/uploads".to_string(),
        ));
        
        // Try to download non-existent file
        let result = storage.download("nonexistent/file.txt").await;
        assert!(result.is_err());
        match result.unwrap_err() {
            StorageError::NotFound(_) => {},
            _ => panic!("Expected NotFound error"),
        }
    }
    
    #[tokio::test]
    async fn test_local_storage_subdirectories() {
        let temp_dir = TempDir::new().unwrap();
        let storage = Arc::new(LocalStorage::new(
            temp_dir.path(),
            "/static/uploads".to_string(),
        ));
        
        let path = "deep/nested/path/file.txt";
        let data = b"Nested file content";
        
        // Upload to nested path
        storage.upload(path, data, "text/plain").await.unwrap();
        
        // Verify it exists
        assert!(storage.exists(path).await.unwrap());
        
        // Verify content
        let downloaded = storage.download(path).await.unwrap();
        assert_eq!(downloaded, data);
    }
    
    #[tokio::test]
    async fn test_extract_storage_path() {
        // Current format: get_url produces "/static/uploads/" + path, so path "uploads/xxx" -> URL "/static/uploads/uploads/xxx"
        assert_eq!(extract_storage_path("/static/uploads/uploads/1771326380345433000_cropped-image.jpg"), "uploads/1771326380345433000_cropped-image.jpg");
        
        // Shorter path: "/static/uploads/file.jpg" with path "file.jpg"
        assert_eq!(extract_storage_path("/static/uploads/file.jpg"), "file.jpg");
        
        // Raw storage path (passthrough)
        assert_eq!(extract_storage_path("uploads/file.jpg"), "uploads/file.jpg");
        
        // Test with leading slash
        assert_eq!(extract_storage_path("/uploads/file.jpg"), "uploads/file.jpg");
        
        // Test full URL (should extract path)
        let url = "https://bucket.s3.region.amazonaws.com/uploads/file.jpg";
        let extracted = extract_storage_path(url);
        assert!(extracted.contains("uploads/file.jpg"));
    }
    
    #[tokio::test]
    async fn test_normalize_path() {
        // Test normal path
        assert_eq!(normalize_path("test/file.jpg").unwrap(), "test/file.jpg");
        
        // Test with leading slash
        assert_eq!(normalize_path("/test/file.jpg").unwrap(), "test/file.jpg");
        
        // Test with trailing slash
        assert_eq!(normalize_path("test/file.jpg/").unwrap(), "test/file.jpg");
        
        // Test with backslashes
        assert_eq!(normalize_path("test\\file.jpg").unwrap(), "test/file.jpg");
        
        // Test path traversal prevention
        assert!(normalize_path("../etc/passwd").is_err());
        assert!(normalize_path("../../file").is_err());
        
        // Test empty path
        assert!(normalize_path("").is_err());
    }
}

