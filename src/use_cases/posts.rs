use crate::types::{Post, PostStatus};
use crate::http::context::HandlerContext;
use crate::http::error::AppError;
use crate::store::{posts, media_assets};
use crate::use_cases::media;
use crate::utils::timestamp;
use tracing::warn;

/// Form data for creating/updating a post
pub struct PostFormData {
    pub caption: String,
    pub tags: Option<String>,
    pub location: Option<String>,
    pub channels: Vec<String>,
    pub channel_specific_data: std::collections::HashMap<String, serde_json::Value>, // Map of channel_id -> JSON data
    pub schedule_type: String,
    pub schedule_time: Option<String>,
    pub media_url: Option<String>,
    pub media_type: String,
    pub action: Option<String>, // "save_draft" or "schedule"
    pub media_asset_id: Option<String>, // If provided, use existing media asset
}

/// Result of creating a post
pub struct CreatePostResult {
    pub post_id: String,
}

/// Result of updating a post
pub struct UpdatePostResult {
    pub post_id: String,
}

/// Parse tags from comma-separated string
fn parse_tags(tags_str: Option<&String>) -> Vec<String> {
    tags_str
        .map(|s| s.split(',').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect())
        .unwrap_or_default()
}

/// Parse schedule time from form data
fn parse_schedule_time(schedule_type: &str, schedule_time_str: Option<&String>) -> Option<u64> {
    match (schedule_type, schedule_time_str) {
        ("now", _) => {
            // Publish Now - schedule for immediately so scheduler picks it up
            Some(timestamp::now())
        }
        ("later", Some(time_str)) => {
            // Parse datetime-local format (YYYY-MM-DDTHH:mm)
            if let Ok(dt) = chrono::NaiveDateTime::parse_from_str(time_str, "%Y-%m-%dT%H:%M") {
                Some(dt.and_utc().timestamp() as u64)
            } else {
                warn!("Failed to parse schedule_time: {}", time_str);
                None
            }
        }
        ("queue", _) => {
            // TODO: Calculate next queue time based on channel schedule configs
            Some(timestamp::now() + 3600)
        }
        _ => None, // invalid
    }
}

/// Determine post status based on action and schedule time
fn determine_post_status(action: Option<&String>, schedule_time: Option<u64>, existing_status: Option<PostStatus>) -> PostStatus {
    if let Some(action_value) = action {
        if action_value.as_str() == "save_draft" {
            PostStatus::Draft
        } else if schedule_time.is_some() {
            PostStatus::Scheduled
        } else {
            existing_status.unwrap_or(PostStatus::Draft)
        }
    } else if schedule_time.is_some() {
        PostStatus::Scheduled
    } else {
        existing_status.unwrap_or(PostStatus::Draft)
    }
}

/// Handle media asset linking for a post
/// Returns the media asset ID to link, if any
async fn handle_media_asset_linking(
    context: &HandlerContext,
    form: &PostFormData,
) -> Result<Option<String>, AppError> {
    if let Some(ref asset_id) = form.media_asset_id {
        // Use existing media asset
        Ok(Some(asset_id.clone()))
    } else if let Some(ref media_url) = form.media_url {
        // Delegate to media use case to find or create asset
        media::find_or_create_media_asset_from_url(context, media_url).await
    } else {
        Ok(None)
    }
}

/// Create a new post from form data
pub async fn create_post(
    context: HandlerContext,
    form: PostFormData,
) -> Result<CreatePostResult, AppError> {
    // Generate post ID and timestamps
    let post_id = format!("post_{}", timestamp::now_nanos());
    let now = timestamp::now();
    
    // Parse tags from comma-separated string
    let tags = parse_tags(form.tags.as_ref());
    
    // Parse schedule_time if provided
    let schedule_time = parse_schedule_time(&form.schedule_type, form.schedule_time.as_ref());

    // Scheduled posts must have at least one channel (scheduler won't pick up posts with no channels)
    if schedule_time.is_some() && form.channels.is_empty() {
        return Err(AppError::validation(
            "Select at least one channel to publish to. Scheduled posts require a channel.",
        ));
    }

    // Build channel-specific data from form
    let channel_specific_data: Vec<(String, serde_json::Value)> = form.channels
        .iter()
        .filter_map(|channel_id| {
            form.channel_specific_data
                .get(channel_id)
                .map(|data| (channel_id.clone(), data.clone()))
        })
        .collect();

    // Determine post status based on action and schedule_time
    let post_status = determine_post_status(form.action.as_ref(), schedule_time, None);
    
    // Handle media asset linking - do this before creating post to avoid borrow issues
    let media_asset_id_to_link = handle_media_asset_linking(&context, &form).await?;
    
    // Create post
    let post = Post {
        id: post_id.clone(),
        user_id: context.user_id.clone(),
        media_url: form.media_url,
        caption: form.caption,
        tags,
        location: form.location,
        media_type: form.media_type,
        status: post_status,
        created_at: now,
        updated_at: now,
    };
    
    // Create post in database
    posts::create_post(&context.state.pool, post, form.channels, channel_specific_data, schedule_time).await?;
    
    // Link post to media asset if we have one
    if let Some(asset_id) = media_asset_id_to_link {
        if let Err(e) = media_assets::link_post_to_media_asset(&context.state.pool, &post_id, &asset_id).await {
            warn!("Failed to link post to media asset: {}", e);
            // Don't fail the post creation if linking fails
        }
    }
    
    Ok(CreatePostResult { post_id })
}

/// Update an existing post from form data
pub async fn update_post(
    context: HandlerContext,
    post_id: String,
    form: PostFormData,
) -> Result<UpdatePostResult, AppError> {
    // Get existing post
    let existing_post = posts::get_post(&context.state.pool, &post_id, &context.user_id).await?
        .ok_or_else(|| AppError::not_found("Post"))?;
    
    let now = timestamp::now();
    
    // Parse tags from comma-separated string
    let tags = parse_tags(form.tags.as_ref());
    
    // Parse schedule_time if provided
    let schedule_time = parse_schedule_time(&form.schedule_type, form.schedule_time.as_ref());

    // Scheduled posts must have at least one channel (scheduler won't pick up posts with no channels)
    if schedule_time.is_some() && form.channels.is_empty() {
        return Err(AppError::validation(
            "Select at least one channel to publish to. Scheduled posts require a channel.",
        ));
    }

    // Build channel-specific data from form
    let channel_specific_data: Vec<(String, serde_json::Value)> = form.channels
        .iter()
        .filter_map(|channel_id| {
            form.channel_specific_data
                .get(channel_id)
                .map(|data| (channel_id.clone(), data.clone()))
        })
        .collect();

    // Use new media_url if uploaded, otherwise keep existing
    let has_new_media = form.media_url.is_some();
    let media_url = if has_new_media {
        form.media_url
    } else {
        existing_post.media_url.clone()
    };
    let media_type = if has_new_media {
        form.media_type
    } else {
        existing_post.media_type
    };
    
    // Determine post status based on action and schedule_time
    let post_status = determine_post_status(form.action.as_ref(), schedule_time, Some(existing_post.status.clone()));
    
    // Update post
    let updated_post = Post {
        id: post_id.clone(),
        user_id: existing_post.user_id,
        media_url,
        caption: form.caption,
        tags,
        location: form.location,
        media_type,
        status: post_status,
        created_at: existing_post.created_at,
        updated_at: now,
    };
    
    // Update post in database
    posts::update_post(&context.state.pool, updated_post, form.channels, channel_specific_data, schedule_time, &context.user_id).await?;
    
    Ok(UpdatePostResult { post_id })
}

/// Delete a post
pub async fn delete_post(
    context: HandlerContext,
    post_id: String,
) -> Result<(), AppError> {
    posts::delete_post(
        &context.state.pool,
        &post_id,
        &context.user_id,
        Some(context.state.storage.as_ref()),
    ).await?;
    
    Ok(())
}

// ============================================================================
// Bulk Operations
// ============================================================================

/// Maximum number of posts that can be processed in a single bulk operation
const MAX_BULK_OPERATION_SIZE: usize = 100;

/// Request for bulk delete operation
pub struct BulkDeleteRequest {
    pub post_ids: Vec<String>,
}

/// Request for bulk status update
pub struct BulkStatusUpdateRequest {
    pub post_ids: Vec<String>,
    pub new_status: PostStatus,
}

/// Request for bulk schedule
pub struct BulkScheduleRequest {
    pub post_ids: Vec<String>,
    pub schedule_time: u64,
}

/// Response for bulk operations
pub struct BulkOperationResult {
    pub success_count: usize,
    pub failed_count: usize,
    pub errors: Vec<String>,
}

impl BulkOperationResult {
    pub fn success(count: usize) -> Self {
        Self {
            success_count: count,
            failed_count: 0,
            errors: Vec::new(),
        }
    }

    pub fn failure(message: String) -> Self {
        Self {
            success_count: 0,
            failed_count: 0,
            errors: vec![message],
        }
    }
}

/// Bulk delete posts
pub async fn bulk_delete_posts(
    context: HandlerContext,
    request: BulkDeleteRequest,
) -> Result<BulkOperationResult, AppError> {
    // Validate: Check max batch size
    if request.post_ids.len() > MAX_BULK_OPERATION_SIZE {
        return Ok(BulkOperationResult::failure(format!(
            "Cannot delete more than {} posts at once",
            MAX_BULK_OPERATION_SIZE
        )));
    }

    if request.post_ids.is_empty() {
        return Ok(BulkOperationResult::failure(
            "No posts selected for deletion".to_string()
        ));
    }

    // Call store layer function (ownership verification happens inside)
    match posts::bulk_delete_posts(
        &context.state.pool,
        &request.post_ids,
        &context.user_id,
        Some(context.state.storage.as_ref()),
    ).await {
        Ok(count) => Ok(BulkOperationResult::success(count)),
        Err(e) => Ok(BulkOperationResult::failure(format!("Failed to delete posts: {}", e))),
    }
}

/// Bulk update post status
pub async fn bulk_update_post_status(
    context: HandlerContext,
    request: BulkStatusUpdateRequest,
) -> Result<BulkOperationResult, AppError> {
    // Validate: Check max batch size
    if request.post_ids.len() > MAX_BULK_OPERATION_SIZE {
        return Ok(BulkOperationResult::failure(format!(
            "Cannot update more than {} posts at once",
            MAX_BULK_OPERATION_SIZE
        )));
    }

    if request.post_ids.is_empty() {
        return Ok(BulkOperationResult::failure(
            "No posts selected for status update".to_string()
        ));
    }

    // Call store layer function
    match posts::bulk_update_post_status(
        &context.state.pool,
        &request.post_ids,
        &context.user_id,
        request.new_status,
    ).await {
        Ok(count) => Ok(BulkOperationResult::success(count)),
        Err(e) => Ok(BulkOperationResult::failure(format!("Failed to update post status: {}", e))),
    }
}

/// Bulk schedule posts
pub async fn bulk_schedule_posts(
    context: HandlerContext,
    request: BulkScheduleRequest,
) -> Result<BulkOperationResult, AppError> {
    // Validate: Check max batch size
    if request.post_ids.len() > MAX_BULK_OPERATION_SIZE {
        return Ok(BulkOperationResult::failure(format!(
            "Cannot schedule more than {} posts at once",
            MAX_BULK_OPERATION_SIZE
        )));
    }

    if request.post_ids.is_empty() {
        return Ok(BulkOperationResult::failure(
            "No posts selected for scheduling".to_string()
        ));
    }

    // Call store layer function
    match posts::bulk_schedule_posts(
        &context.state.pool,
        &request.post_ids,
        &context.user_id,
        request.schedule_time,
    ).await {
        Ok(count) => Ok(BulkOperationResult::success(count)),
        Err(e) => Ok(BulkOperationResult::failure(format!("Failed to schedule posts: {}", e))),
    }
}

