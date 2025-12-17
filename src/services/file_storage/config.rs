use super::{StorageBackend, StorageError};
use super::local::LocalStorage;
use super::s3::S3Storage;
use std::sync::Arc;
use std::path::PathBuf;
use tracing::warn;

/// Storage backend configuration
#[derive(Debug, Clone)]
pub enum StorageConfig {
    Local {
        base_path: PathBuf,
        url_prefix: String,
    },
    S3 {
        bucket: String,
        region: String,
        access_key_id: String,
        secret_access_key: String,
        endpoint: Option<String>,
        public_url_prefix: Option<String>,
    },
}

/// S3 configuration struct
#[derive(Debug, Clone)]
pub struct S3Config {
    pub bucket: String,
    pub region: String,
    pub access_key_id: String,
    pub secret_access_key: String,
    pub endpoint: Option<String>,
    pub public_url_prefix: Option<String>,
}

/// Create a storage backend from configuration
pub async fn create_storage_backend(config: StorageConfig) -> Result<Arc<dyn StorageBackend>, StorageError> {
    match config {
        StorageConfig::Local { base_path, url_prefix } => {
            Ok(Arc::new(LocalStorage::new(base_path, url_prefix)))
        }
        StorageConfig::S3 {
            bucket,
            region,
            access_key_id,
            secret_access_key,
            endpoint,
            public_url_prefix,
        } => {
            let s3_config = S3Config {
                bucket,
                region,
                access_key_id,
                secret_access_key,
                endpoint,
                public_url_prefix,
            };
            S3Storage::new(s3_config)
                .await
                .map(|s| Arc::new(s) as Arc<dyn StorageBackend>)
                .map_err(|e| StorageError::Other(format!("Failed to create S3 storage: {}", e)))
        }
    }
}

/// Load storage configuration from environment variables
pub fn load_config_from_env() -> Result<StorageConfig, StorageError> {
    let backend = std::env::var("STORAGE_BACKEND")
        .unwrap_or_else(|_| "local".to_string())
        .to_lowercase();
    
    match backend.as_str() {
        "local" => {
            let base_path = std::env::var("STORAGE_LOCAL_PATH")
                .unwrap_or_else(|_| "static/uploads".to_string());
            let url_prefix = std::env::var("STORAGE_LOCAL_URL_PREFIX")
                .unwrap_or_else(|_| "/static/uploads".to_string());
            
            Ok(StorageConfig::Local {
                base_path: PathBuf::from(base_path),
                url_prefix,
            })
        }
        "s3" => {
            let bucket = std::env::var("S3_BUCKET")
                .map_err(|_| StorageError::Other("S3_BUCKET environment variable is required".to_string()))?;
            let region = std::env::var("S3_REGION")
                .map_err(|_| StorageError::Other("S3_REGION environment variable is required".to_string()))?;
            let access_key_id = std::env::var("AWS_ACCESS_KEY_ID")
                .map_err(|_| StorageError::Other("AWS_ACCESS_KEY_ID environment variable is required".to_string()))?;
            let secret_access_key = std::env::var("AWS_SECRET_ACCESS_KEY")
                .map_err(|_| StorageError::Other("AWS_SECRET_ACCESS_KEY environment variable is required".to_string()))?;
            
            let endpoint = std::env::var("S3_ENDPOINT").ok();
            let public_url_prefix = std::env::var("S3_PUBLIC_URL_PREFIX").ok();
            
            Ok(StorageConfig::S3 {
                bucket,
                region,
                access_key_id,
                secret_access_key,
                endpoint,
                public_url_prefix,
            })
        }
        _ => {
            warn!("Unknown storage backend: {}, defaulting to local", backend);
            Ok(StorageConfig::Local {
                base_path: PathBuf::from("static/uploads"),
                url_prefix: "/static/uploads".to_string(),
            })
        }
    }
}

