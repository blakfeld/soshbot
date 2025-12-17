use super::{StorageBackend, StorageError, normalize_path, extract_storage_path};
use super::config::S3Config;
use aws_sdk_s3::{Client as S3Client, primitives::ByteStream, error::ProvideErrorMetadata};
use aws_config::{BehaviorVersion, Region};
use tracing::{error, warn};

/// S3 storage backend
/// Stores files in AWS S3 or S3-compatible services
pub struct S3Storage {
    client: S3Client,
    config: S3Config,
}

impl S3Storage {
    /// Create a new S3Storage instance
    pub async fn new(config: S3Config) -> Result<Self, StorageError> {
        if config.bucket.is_empty() {
            return Err(StorageError::Other("S3 bucket name cannot be empty".to_string()));
        }
        if config.region.is_empty() {
            return Err(StorageError::Other("S3 region cannot be empty".to_string()));
        }
        
        // Build AWS config builder
        let mut config_builder = aws_config::defaults(BehaviorVersion::latest())
            .region(Region::new(config.region.clone()));
        
        // Override credentials if provided
        if !config.access_key_id.is_empty() && !config.secret_access_key.is_empty() {
            use aws_sdk_s3::config::Credentials;
            
            let credentials = Credentials::new(
                config.access_key_id.clone(),
                config.secret_access_key.clone(),
                None,
                None,
                "soshbot",
            );
            
            config_builder = config_builder.credentials_provider(credentials);
        }
        
        let aws_config = config_builder.load().await;
        
        // Build S3 config with optional custom endpoint
        let mut s3_config_builder = aws_sdk_s3::config::Builder::from(&aws_config);
        
        // Override endpoint if provided (for S3-compatible services like MinIO)
        if let Some(ref endpoint) = config.endpoint {
            s3_config_builder = s3_config_builder.endpoint_url(endpoint);
        }
        
        let s3_config = s3_config_builder.build();
        let client = S3Client::from_conf(s3_config);
        
        Ok(Self { client, config })
    }
    
    /// Get the bucket name
    fn bucket(&self) -> &str {
        &self.config.bucket
    }
}

#[async_trait::async_trait]
impl StorageBackend for S3Storage {
    async fn upload(&self, path: &str, data: &[u8], content_type: &str) -> Result<String, StorageError> {
        let normalized = normalize_path(path)?;
        let bucket = self.bucket();
        
        // Use multipart upload for large files (>5MB)
        const MULTIPART_THRESHOLD: usize = 5 * 1024 * 1024; // 5MB
        
        if data.len() > MULTIPART_THRESHOLD {
            // For now, use regular upload even for large files
            // TODO: Implement multipart upload for better performance
            warn!("Large file upload ({} bytes), consider implementing multipart upload", data.len());
        }
        
        let body = ByteStream::from(data.to_vec());
        
        let result = self.client
            .put_object()
            .bucket(bucket)
            .key(&normalized)
            .content_type(content_type)
            .body(body)
            .send()
            .await;
        
        match result {
            Ok(_) => Ok(normalized),
            Err(e) => {
                error!(?e, "Failed to upload file to S3: {}", normalized);
                Err(StorageError::NetworkError(format!("S3 upload failed: {}", e)))
            }
        }
    }
    
    async fn download(&self, path: &str) -> Result<Vec<u8>, StorageError> {
        let normalized = normalize_path(path)?;
        let bucket = self.bucket();
        
        let result = self.client
            .get_object()
            .bucket(bucket)
            .key(&normalized)
            .send()
            .await;
        
        match result {
            Ok(output) => {
                let data = output
                    .body
                    .collect()
                    .await
                    .map_err(|e| StorageError::NetworkError(format!("Failed to read S3 object body: {}", e)))?;
                
                Ok(data.to_vec())
            }
            Err(e) => {
                // Check if it's a "NoSuchKey" error
                let error_code = e.code();
                if error_code == Some("NoSuchKey") {
                    Err(StorageError::NotFound(format!("File not found in S3: {}", normalized)))
                } else {
                    error!(?e, "Failed to download file from S3: {}", normalized);
                    Err(StorageError::NetworkError(format!("S3 download failed: {}", e)))
                }
            }
        }
    }
    
    async fn delete(&self, path: &str) -> Result<(), StorageError> {
        let normalized = normalize_path(path)?;
        let bucket = self.bucket();
        
        let result = self.client
            .delete_object()
            .bucket(bucket)
            .key(&normalized)
            .send()
            .await;
        
        match result {
            Ok(_) => Ok(()),
            Err(e) => {
                // Check if it's a "NoSuchKey" error - file doesn't exist, but that's okay for delete
                let error_code = e.code();
                if error_code == Some("NoSuchKey") {
                    Ok(())
                } else {
                    error!(?e, "Failed to delete file from S3: {}", normalized);
                    Err(StorageError::NetworkError(format!("S3 delete failed: {}", e)))
                }
            }
        }
    }
    
    async fn exists(&self, path: &str) -> Result<bool, StorageError> {
        let normalized = normalize_path(path)?;
        let bucket = self.bucket();
        
        let result = self.client
            .head_object()
            .bucket(bucket)
            .key(&normalized)
            .send()
            .await;
        
        match result {
            Ok(_) => Ok(true),
            Err(e) => {
                // Check if it's a "NotFound" or "NoSuchKey" error
                let error_code = e.code();
                if error_code == Some("NotFound") || error_code == Some("NoSuchKey") {
                    Ok(false)
                } else {
                    error!(?e, "Failed to check file existence in S3: {}", normalized);
                    Err(StorageError::NetworkError(format!("S3 exists check failed: {}", e)))
                }
            }
        }
    }
    
    fn get_url(&self, path: &str) -> String {
        let normalized = match normalize_path(path) {
            Ok(p) => p,
            Err(_) => extract_storage_path(path),
        };
        
        // If public URL prefix is configured, use it
        if let Some(ref prefix) = self.config.public_url_prefix {
            return format!("{}/{}", prefix.trim_end_matches('/'), normalized);
        }
        
        // Otherwise, generate S3 URL
        // Format: https://{bucket}.s3.{region}.amazonaws.com/{path}
        if let Some(ref endpoint) = self.config.endpoint {
            // Custom endpoint (e.g., MinIO)
            format!("{}/{}/{}", endpoint.trim_end_matches('/'), self.config.bucket, normalized)
        } else {
            format!(
                "https://{}.s3.{}.amazonaws.com/{}",
                self.config.bucket,
                self.config.region,
                normalized
            )
        }
    }
    
    async fn copy(&self, from: &str, to: &str) -> Result<(), StorageError> {
        let from_normalized = normalize_path(from)?;
        let to_normalized = normalize_path(to)?;
        let bucket = self.bucket();
        
        let copy_source = format!("{}/{}", bucket, from_normalized);
        
        let result = self.client
            .copy_object()
            .bucket(bucket)
            .copy_source(copy_source)
            .key(&to_normalized)
            .send()
            .await;
        
        match result {
            Ok(_) => Ok(()),
            Err(e) => {
                error!(?e, "Failed to copy file in S3: {} -> {}", from_normalized, to_normalized);
                Err(StorageError::NetworkError(format!("S3 copy failed: {}", e)))
            }
        }
    }
}

