use axum::response::{IntoResponse, Response};
use axum::http::StatusCode;
use thiserror::Error;

/// Unified application error type
/// This provides consistent error handling across the entire application
/// and automatically converts errors to appropriate HTTP responses.
#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    
    #[error("Storage error: {0}")]
    Storage(#[from] crate::services::file_storage::StorageError),
    
    #[error("Authentication required")]
    Unauthorized,
    
    #[error("Forbidden: {0}")]
    Forbidden(String),
    
    #[error("Not found: {0}")]
    NotFound(String),
    
    #[error("Validation error: {0}")]
    Validation(String),
    
    #[error("Internal error: {0}")]
    Internal(String),
    
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            AppError::Database(e) => {
                tracing::error!(?e, "Database error");
                (StatusCode::INTERNAL_SERVER_ERROR, "Database error".to_string())
            }
            AppError::Storage(e) => {
                tracing::error!(?e, "Storage error");
                (StatusCode::INTERNAL_SERVER_ERROR, format!("Storage error: {}", e))
            }
            AppError::Unauthorized => {
                (StatusCode::UNAUTHORIZED, "Authentication required".to_string())
            }
            AppError::Forbidden(msg) => {
                (StatusCode::FORBIDDEN, msg.clone())
            }
            AppError::NotFound(msg) => {
                (StatusCode::NOT_FOUND, msg.clone())
            }
            AppError::Validation(msg) => {
                (StatusCode::BAD_REQUEST, msg.clone())
            }
            AppError::Internal(msg) => {
                tracing::error!("Internal error: {}", msg);
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error".to_string())
            }
            AppError::Serialization(e) => {
                tracing::error!(?e, "Serialization error");
                (StatusCode::BAD_REQUEST, "Invalid request format".to_string())
            }
        };
        
        (status, message).into_response()
    }
}

/// Helper functions for creating common error types
impl AppError {
    pub fn not_found(resource: &str) -> Self {
        AppError::NotFound(format!("{} not found", resource))
    }
    
    pub fn unauthorized() -> Self {
        AppError::Unauthorized
    }
    
    pub fn forbidden(reason: &str) -> Self {
        AppError::Forbidden(reason.to_string())
    }
    
    pub fn validation(msg: &str) -> Self {
        AppError::Validation(msg.to_string())
    }
    
    pub fn internal(msg: &str) -> Self {
        AppError::Internal(msg.to_string())
    }
}

/// Helper to convert anyhow::Error to AppError
/// This is a temporary helper during migration from anyhow to AppError
/// Once store functions are migrated to return AppError directly, this can be removed
impl From<anyhow::Error> for AppError {
    fn from(err: anyhow::Error) -> Self {
        // Try to downcast to sqlx::Error first
        match err.downcast::<sqlx::Error>() {
            Ok(db_err) => {
                // sqlx::Error doesn't implement Clone, so we need to reconstruct
                // For now, convert to string and use Internal - we'll improve this when
                // store functions are migrated to return AppError directly
                AppError::Internal(format!("Database error: {}", db_err))
            }
            Err(err) => {
                // Try to downcast to StorageError
                match err.downcast::<crate::services::file_storage::StorageError>() {
                    Ok(storage_err) => {
                        // StorageError doesn't implement Clone either
                        AppError::Internal(format!("Storage error: {}", storage_err))
                    }
                    Err(err) => {
                        // Otherwise, treat as internal error
                        AppError::Internal(err.to_string())
                    }
                }
            }
        }
    }
}

