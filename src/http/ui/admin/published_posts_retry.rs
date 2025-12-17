use axum::{
    extract::Path,
    response::{IntoResponse, Redirect},
};
use crate::store::published_posts;
use crate::http::context::HandlerContext;
use crate::http::error::AppError;

/// Manual retry of a failed post
pub async fn retry_published_post(
    context: HandlerContext,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    // Get the failed post
    let failed_post = published_posts::get_published_post(&context.state.pool, &id, &context.user_id).await?
        .ok_or_else(|| AppError::not_found("Published post"))?;
    
    // Verify it's a failed post
    if failed_post.status != "failed" {
        return Err(AppError::validation("Post is not in failed status"));
    }
    
    // Check if we can retry
    if failed_post.retry_count >= failed_post.max_retries {
        return Err(AppError::validation("Maximum retries reached"));
    }
    
    // Trigger immediate retry by setting next_retry_at to now
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    
    published_posts::update_retry_info(
        &context.state.pool,
        &id,
        failed_post.retry_count,
        failed_post.last_retry_at,
        Some(now),
    ).await?;
    
    // Redirect back to published posts page
    Ok(Redirect::to("/admin/published?status=failed"))
}


