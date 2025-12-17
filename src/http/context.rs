use axum::extract::FromRequestParts;
use axum::extract::Extension;
use axum::http::request::Parts;
use crate::http::state::AppState;
use crate::http::error::AppError;

/// Handler context that combines application state with authenticated user ID
/// This extractor eliminates the need to manually extract user_id in every handler
/// and provides type-safe access to both state and user context.
///
/// To use this in a handler:
/// ```rust,no_run
/// use soshbot::http::context::HandlerContext;
/// use soshbot::http::error::AppError;
/// use axum::response::IntoResponse;
/// 
/// pub async fn my_handler(context: HandlerContext) -> Result<impl IntoResponse, AppError> {
///     let pool = &context.state.pool;
///     let user_id = &context.user_id;
///     // ...
///     # Ok(axum::response::Html("".to_string()))
/// }
/// ```
pub struct HandlerContext {
    pub state: AppState,
    pub user_id: String,
}

// Implementation using Extension for now (can migrate to State later)
impl FromRequestParts<()> for HandlerContext {
    type Rejection = AppError;
    
    async fn from_request_parts(
        parts: &mut Parts,
        _state: &(),
    ) -> Result<Self, Self::Rejection> {
        // Extract AppState from Extension
        let Extension(app_state) = Extension::<AppState>::from_request_parts(parts, _state)
            .await
            .map_err(|_| AppError::internal("Missing app state"))?;
        
        // Extract user_id from request extensions (set by require_auth middleware)
        let user_id = parts.extensions
            .get::<String>()
            .cloned()
            .ok_or(AppError::unauthorized())?;
        
        Ok(HandlerContext {
            state: app_state,
            user_id,
        })
    }
}

