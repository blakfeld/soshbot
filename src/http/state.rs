use crate::db::AppPool;
use crate::services::file_storage::StorageBackend;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

/// Application state containing shared dependencies
/// This is used with Axum's State extractor to provide type-safe access
/// to the database pool and storage backend throughout the application.
#[derive(Clone)]
pub struct AppState {
    pub pool: AppPool,
    pub storage: Arc<dyn StorageBackend>,
    /// Readiness state: true when application is ready to serve traffic
    /// Set to true after database connection, migrations, and services are initialized
    pub readiness: Arc<AtomicBool>,
}

