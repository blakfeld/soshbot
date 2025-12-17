use axum::Router;
use tower_http::services::ServeDir;
use axum::extract::{DefaultBodyLimit, Extension};
use axum::routing::{get, post};
use super::admin::admin_routes;
use super::health::{healthcheck, readiness_check, liveness_check};
use crate::http::auth::{login_page, register_page, login, register, logout};
use crate::http::state::AppState;
use crate::services::file_storage::StorageBackend;
use crate::db::AppPool;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

pub fn routes(pool: AppPool, storage: Arc<dyn StorageBackend>, readiness: Arc<AtomicBool>) -> Router {
    let state = AppState {
        pool: pool.clone(),
        storage: storage.clone(),
        readiness: readiness.clone(),
    };
    
    Router::new()
        .route("/", get(|| async { axum::response::Redirect::to("/admin") }))
        .route("/login", get(login_page).post(login))
        .route("/register", get(register_page).post(register))
        .route("/logout", post(logout))
        // Healthcheck endpoints (public, no authentication required)
        .route("/health", get(healthcheck))
        .route("/health/ready", get(readiness_check))
        .route("/health/live", get(liveness_check))
        .nest("/admin", admin_routes(state.clone()))
        .nest_service("/static", ServeDir::new("static"))
        .layer(DefaultBodyLimit::max(100 * 1024 * 1024)) // 100 MB limit for file uploads
        // Keep Extension layers for backward compatibility during migration
        .layer(Extension(pool))
        .layer(Extension(storage))
        // Store AppState in extensions for HandlerContext to access
        .layer(Extension(state))
}
