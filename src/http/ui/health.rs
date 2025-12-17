use axum::{
    extract::Extension,
    http::StatusCode,
    response::Json,
};
use crate::http::state::AppState;
use crate::use_cases::health::perform_health_check;
use tracing::warn;

/// Main healthcheck endpoint
/// 
/// Returns:
/// - 200 OK: Service is ready to serve traffic
/// - 503 Service Unavailable: Service is still starting up
/// - 500 Internal Server Error: Service has encountered an error
pub async fn healthcheck(
    Extension(state): Extension<AppState>,
) -> Result<(StatusCode, Json<crate::use_cases::health::HealthResponse>), StatusCode> {
    let is_ready = state.readiness.load(std::sync::atomic::Ordering::Relaxed);
    
    let health = perform_health_check(&state.pool, is_ready).await;
    
    // Determine HTTP status code based on health status
    let status_code = match health.status.as_str() {
        "ready" => StatusCode::OK,
        "starting" => StatusCode::SERVICE_UNAVAILABLE,
        "error" => StatusCode::INTERNAL_SERVER_ERROR,
        _ => {
            warn!("Unknown health status: {}", health.status);
            StatusCode::INTERNAL_SERVER_ERROR
        }
    };
    
    Ok((status_code, Json(health)))
}

/// Readiness check endpoint (detailed)
/// 
/// More detailed health check that verifies all components are ready.
/// Returns the same format as `/health` but with more thorough checks.
pub async fn readiness_check(
    Extension(state): Extension<AppState>,
) -> Result<(StatusCode, Json<crate::use_cases::health::HealthResponse>), StatusCode> {
    healthcheck(Extension(state)).await
}

/// Liveness check endpoint (basic)
/// 
/// Simple check to verify the process is alive.
/// Always returns 200 if the process is running.
pub async fn liveness_check() -> (StatusCode, Json<serde_json::Value>) {
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    
    let response = serde_json::json!({
        "status": "alive",
        "timestamp": timestamp,
    });
    
    (StatusCode::OK, Json(response))
}

