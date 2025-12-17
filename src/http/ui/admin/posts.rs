use axum::{
    extract::{Path, Multipart, Form},
    response::{Html, IntoResponse, Redirect},
};
use askama::Template;
use super::index::ChannelSidebar;
use crate::store::{posts, channels};
use crate::types::Post;
use crate::http::context::HandlerContext;
use crate::http::error::AppError;
use crate::services::file_storage::StorageBackend;
use crate::use_cases::posts::{
    PostFormData, create_post, update_post, delete_post,
    BulkDeleteRequest, BulkStatusUpdateRequest, BulkScheduleRequest,
    bulk_delete_posts, bulk_update_post_status, bulk_schedule_posts,
};
use std::path::Path as StdPath;
use std::sync::Arc;

// PostFormData is now in use_cases::posts

async fn parse_multipart_form(
    mut multipart: Multipart,
    storage: Arc<dyn StorageBackend>,
) -> Result<PostFormData, AppError> {
    use crate::services::media_processing::get_mime_type_from_filename;
    use std::time::{SystemTime, UNIX_EPOCH};
    use tracing::info;
    let mut caption = String::new();
    let mut tags = None;
    let mut location = None;
    let mut channels = Vec::new();
    let mut schedule_type = "now".to_string();
    let mut schedule_time = None;
    let mut media_url = None;
    let mut media_type = "image".to_string();
    let mut action = None;
    let mut media_asset_id = None;
    
    while let Some(field) = multipart.next_field().await
        .map_err(|e| AppError::validation(&format!("Failed to read multipart field: {}", e)))? {
        let field_name = field.name().unwrap_or("").to_string();
        
        // For file fields, get file_name before reading bytes (which consumes the field)
        let is_media_field = field_name == "media";
        let file_name_opt = if is_media_field {
            field.file_name().map(|s| s.to_string())
        } else {
            None
        };
        
        let field_data = field.bytes().await
            .map_err(|e| AppError::validation(&format!("Failed to read field data: {}", e)))?;
        
        match field_name.as_str() {
            "caption" => {
                caption = String::from_utf8(field_data.to_vec())
                    .map_err(|e| AppError::validation(&format!("Invalid UTF-8 in caption: {}", e)))?;
            }
            "tags" => {
                let tags_str = String::from_utf8(field_data.to_vec())
                    .map_err(|e| AppError::validation(&format!("Invalid UTF-8 in tags: {}", e)))?;
                if !tags_str.is_empty() {
                    tags = Some(tags_str);
                }
            }
            "location" => {
                let location_str = String::from_utf8(field_data.to_vec())
                    .map_err(|e| AppError::validation(&format!("Invalid UTF-8 in location: {}", e)))?;
                if !location_str.is_empty() {
                    location = Some(location_str);
                }
            }
            "channels[]" => {
                let channel_id = String::from_utf8(field_data.to_vec())
                    .map_err(|e| AppError::validation(&format!("Invalid UTF-8 in channel: {}", e)))?;
                if !channel_id.is_empty() {
                    channels.push(channel_id);
                }
            }
            "schedule_type" => {
                schedule_type = String::from_utf8(field_data.to_vec())
                    .map_err(|e| AppError::validation(&format!("Invalid UTF-8 in schedule_type: {}", e)))?;
            }
            "schedule_time" => {
                let time_str = String::from_utf8(field_data.to_vec())
                    .map_err(|e| AppError::validation(&format!("Invalid UTF-8 in schedule_time: {}", e)))?;
                if !time_str.is_empty() {
                    schedule_time = Some(time_str);
                }
            }
            "action" => {
                let action_str = String::from_utf8(field_data.to_vec())
                    .map_err(|e| AppError::validation(&format!("Invalid UTF-8 in action: {}", e)))?;
                if !action_str.is_empty() {
                    action = Some(action_str);
                }
            }
            "media_asset_id" => {
                let asset_id = String::from_utf8(field_data.to_vec())
                    .map_err(|e| AppError::validation(&format!("Invalid UTF-8 in media_asset_id: {}", e)))?;
                if !asset_id.is_empty() {
                    media_asset_id = Some(asset_id);
                }
            }
            "media" => {
                // Handle file upload
                if !field_data.is_empty() {
                    let file_name = file_name_opt.unwrap_or_else(|| "upload".to_string());
                    
                    // Determine media type from file extension
                    let ext = StdPath::new(&file_name)
                        .extension()
                        .and_then(|s| s.to_str())
                        .unwrap_or("")
                        .to_lowercase();
                    
                    media_type = if matches!(ext.as_str(), "mp4" | "mov" | "avi" | "webm") {
                        "video".to_string()
                    } else {
                        "image".to_string()
                    };
                    
                    // Generate unique filename
                    let timestamp = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap()
                        .as_nanos();
                    let new_filename = format!("{}_{}", timestamp, file_name);
                    
                    // Determine content type
                    let content_type = get_mime_type_from_filename(&file_name);
                    
                    // Upload to storage backend
                    let storage_path = format!("uploads/{}", new_filename);
                    let stored_path = storage.upload(&storage_path, &field_data, &content_type).await?;
                    
                    // Generate URL using storage backend
                    let url = storage.get_url(&stored_path);
                    media_url = Some(url);
                    info!("Uploaded file: {} -> {}", file_name, stored_path);
                }
            }
            _ => {
                // Ignore unknown fields
            }
        }
    }
    
    Ok(PostFormData {
        caption,
        tags,
        location,
        channels,
        schedule_type,
        schedule_time,
        media_url,
        media_type,
        action,
        media_asset_id,
    })
}

pub struct PostDisplay {
    pub post: Post,
    pub channels: Vec<ChannelSidebar>,
    pub scheduled_time: Option<u64>,
}

#[derive(Template)]
#[template(path = "pages/admin/posts/index.html.j2")]
pub struct PostsIndexTemplate {
    pub channels: Vec<ChannelSidebar>,
    pub new_channel_url: String,
    pub manage_channels_url: String,
    pub all_posts: Vec<PostDisplay>,
}

#[derive(Template)]
#[template(path = "pages/admin/posts/new.html.j2")]
pub struct PostNewTemplate {
    pub channels: Vec<ChannelSidebar>,
    pub new_channel_url: String,
    pub manage_channels_url: String,
    pub available_channels: Vec<ChannelSidebar>,
}

#[derive(Template)]
#[template(path = "pages/admin/posts/edit.html.j2")]
pub struct PostEditTemplate {
    pub channels: Vec<ChannelSidebar>,
    pub new_channel_url: String,
    pub manage_channels_url: String,
    pub post: Option<PostDisplay>,
    pub available_channels: Vec<ChannelSidebar>,
    pub selected_channel_ids: Vec<String>,
}

impl PostEditTemplate {
    pub fn has_post(&self) -> bool {
        self.post.is_some()
    }
    
    pub fn post_id(&self) -> &str {
        self.post.as_ref().map(|p| p.post.id.as_str()).unwrap_or("")
    }
    
    pub fn caption(&self) -> &str {
        self.post.as_ref().map(|p| p.post.caption.as_str()).unwrap_or("")
    }
    
    pub fn tags_string(&self) -> String {
        self.post.as_ref()
            .map(|p| p.post.tags.join(", "))
            .unwrap_or_default()
    }
    
    pub fn location(&self) -> &str {
        self.post.as_ref()
            .and_then(|p| p.post.location.as_deref())
            .unwrap_or("")
    }
    
    pub fn media_url(&self) -> Option<&str> {
        self.post.as_ref()
            .and_then(|p| p.post.media_url.as_deref())
    }
    
    pub fn is_channel_selected(&self, channel_id: &str) -> bool {
        self.selected_channel_ids.iter().any(|id| id == channel_id)
    }
}

pub async fn posts_index(
    context: HandlerContext,
) -> Result<impl IntoResponse, AppError> {
    // Fetch all posts for user
    let posts_data = posts::list_scheduled_posts(&context.state.pool, &context.user_id).await?;
    let all_posts: Vec<PostDisplay> = posts_data
        .into_iter()
        .map(|(post, channels, scheduled_time)| {
            let channel_sidebars: Vec<ChannelSidebar> = channels
                .into_iter()
                .map(|ch| {
                    let channel_id = ch.id.clone();
                    ChannelSidebar {
                        id: channel_id.clone(),
                        name: ch.name,
                        url: format!("/admin/channels/{}", channel_id),
                        icon: match ch.channel_type {
                            crate::types::ChannelType::Instagram => "bi bi-instagram".to_string(),
                        },
                        active: false,
                    }
                })
                .collect();
            
            PostDisplay {
                post,
                channels: channel_sidebars,
                scheduled_time,
            }
        })
        .collect();

    let template = PostsIndexTemplate {
        channels: vec![
            ChannelSidebar {
                id: "1".to_string(),
                name: "All Channels".to_string(),
                url: "/admin".to_string(),
                icon: "bi bi-grid-3x3-gap".to_string(),
                active: false,
            },
        ],
        new_channel_url: "/admin/channels/new".to_string(),
        manage_channels_url: "/admin/channels/manage".to_string(),
        all_posts,
    };

    let body = template
        .render()
        .map_err(|e| AppError::internal(&format!("Failed to render posts index template: {}", e)))?;
    
    Ok(Html(body))
}

pub async fn post_new(
    context: HandlerContext,
) -> Result<impl IntoResponse, AppError> {
    // Fetch available channels for user
    let user_channels = channels::list_channels(&context.state.pool, &context.user_id).await?;
    let available_channels: Vec<ChannelSidebar> = user_channels
        .into_iter()
        .map(|ch| ChannelSidebar {
            id: ch.id.clone(),
            name: ch.name,
            url: format!("/admin/channels/{}", ch.id),
            icon: match ch.channel_type {
                crate::types::ChannelType::Instagram => "bi bi-instagram".to_string(),
            },
            active: false,
        })
        .collect();

    let template = PostNewTemplate {
        channels: vec![
            ChannelSidebar {
                id: "1".to_string(),
                name: "All Channels".to_string(),
                url: "/admin".to_string(),
                icon: "bi bi-grid-3x3-gap".to_string(),
                active: false,
            },
        ],
        new_channel_url: "/admin/channels/new".to_string(),
        manage_channels_url: "/admin/channels/manage".to_string(),
        available_channels,
    };

    let body = template
        .render()
        .map_err(|e| AppError::internal(&format!("Failed to render post new template: {}", e)))?;
    
    Ok(Html(body))
}

pub async fn post_create(
    context: HandlerContext,
    multipart: Multipart,
) -> Result<impl IntoResponse, AppError> {
    // Parse multipart form data
    let form = parse_multipart_form(multipart, context.state.storage.clone()).await?;
    
    // Delegate to use case
    create_post(context, form).await?;
    
    Ok(Redirect::to("/admin/posts/manage"))
}

pub async fn post_edit(
    context: HandlerContext,
    Path(post_id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    // Fetch post from database
    let post_opt = posts::get_post(&context.state.pool, &post_id, &context.user_id).await?;
    let post_channels = posts::get_post_channels(&context.state.pool, &post_id, &context.user_id).await?;
    
    let selected_channel_ids: Vec<String> = post_channels.iter().map(|pc| pc.channel_id.clone()).collect();
    
    let post_display = post_opt.map(|post| {
        // TODO: Fetch actual channels and convert to ChannelSidebar
        let channels = Vec::new();
        PostDisplay {
            post,
            channels,
            scheduled_time: None, // TODO: Fetch scheduled time
        }
    });
    
    let available_channels = channels::list_channels(&context.state.pool, &context.user_id).await?
        .into_iter()
        .map(|ch| ChannelSidebar {
            id: ch.id.clone(),
            name: ch.name,
            url: format!("/admin/channels/{}", ch.id),
            icon: match ch.channel_type {
                crate::types::ChannelType::Instagram => "bi bi-instagram".to_string(),
            },
            active: false,
        })
        .collect();
    
    let template = PostEditTemplate {
        channels: vec![
            ChannelSidebar {
                id: "1".to_string(),
                name: "All Channels".to_string(),
                url: "/admin".to_string(),
                icon: "bi bi-grid-3x3-gap".to_string(),
                active: false,
            },
        ],
        new_channel_url: "/admin/channels/new".to_string(),
        manage_channels_url: "/admin/channels/manage".to_string(),
        post: post_display,
        selected_channel_ids,
        available_channels,
    };

    let body = template
        .render()
        .map_err(|e| AppError::internal(&format!("Failed to render post edit template: {}", e)))?;
    
    Ok(Html(body))
}

pub async fn post_update(
    context: HandlerContext,
    Path(post_id): Path<String>,
    multipart: Multipart,
) -> Result<impl IntoResponse, AppError> {
    // Parse multipart form data
    let form = parse_multipart_form(multipart, context.state.storage.clone()).await?;
    
    // Delegate to use case
    update_post(context, post_id, form).await?;
    
    Ok(Redirect::to("/admin/posts/manage"))
}

pub async fn post_delete(
    context: HandlerContext,
    Path(post_id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    // Delegate to use case
    delete_post(context, post_id).await?;
    
    Ok(Redirect::to("/admin/posts/manage"))
}

// ============================================================================
// Bulk Operations Handlers
// ============================================================================

use serde::Deserialize;

#[derive(Deserialize)]
pub struct BulkDeleteForm {
    #[serde(rename = "post_ids[]")]
    pub post_ids: Vec<String>,
}

#[derive(Deserialize)]
pub struct BulkStatusUpdateForm {
    #[serde(rename = "post_ids[]")]
    pub post_ids: Vec<String>,
    pub status: String,
}

#[derive(Deserialize)]
pub struct BulkScheduleForm {
    #[serde(rename = "post_ids[]")]
    pub post_ids: Vec<String>,
    pub schedule_time: String, // ISO format datetime (YYYY-MM-DDTHH:MM)
}

/// POST /admin/posts/bulk/delete
pub async fn bulk_delete_posts_handler(
    context: HandlerContext,
    Form(form): Form<BulkDeleteForm>,
) -> Result<impl IntoResponse, AppError> {
    let request = BulkDeleteRequest {
        post_ids: form.post_ids,
    };
    
    let result = bulk_delete_posts(context, request).await?;
    
    if result.failed_count > 0 || !result.errors.is_empty() {
        // TODO: Add flash message for errors
        tracing::warn!("Bulk delete had failures: {:?}", result.errors);
    }
    
    Ok(Redirect::to("/admin/posts/manage"))
}

/// POST /admin/posts/bulk/status
pub async fn bulk_update_status_handler(
    context: HandlerContext,
    Form(form): Form<BulkStatusUpdateForm>,
) -> Result<impl IntoResponse, AppError> {
    // Parse status string to PostStatus
    let new_status = crate::types::PostStatus::parse(&form.status);
    
    let request = BulkStatusUpdateRequest {
        post_ids: form.post_ids,
        new_status,
    };
    
    let result = bulk_update_post_status(context, request).await?;
    
    if result.failed_count > 0 || !result.errors.is_empty() {
        tracing::warn!("Bulk status update had failures: {:?}", result.errors);
    }
    
    Ok(Redirect::to("/admin/posts/manage"))
}

/// POST /admin/posts/bulk/schedule
pub async fn bulk_schedule_posts_handler(
    context: HandlerContext,
    Form(form): Form<BulkScheduleForm>,
) -> Result<impl IntoResponse, AppError> {
    // Parse datetime-local format (YYYY-MM-DDTHH:MM)
    let schedule_time = chrono::NaiveDateTime::parse_from_str(&form.schedule_time, "%Y-%m-%dT%H:%M")
        .map_err(|e| AppError::validation(&format!("Invalid schedule time format: {}", e)))?
        .and_utc()
        .timestamp() as u64;
    
    let request = BulkScheduleRequest {
        post_ids: form.post_ids,
        schedule_time,
    };
    
    let result = bulk_schedule_posts(context, request).await?;
    
    if result.failed_count > 0 || !result.errors.is_empty() {
        tracing::warn!("Bulk schedule had failures: {:?}", result.errors);
    }
    
    Ok(Redirect::to("/admin/posts/manage"))
}

