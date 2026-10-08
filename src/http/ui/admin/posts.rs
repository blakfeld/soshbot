use axum::{
    extract::{Path, Multipart, Form},
    response::{Html, IntoResponse, Redirect},
};
use askama::Template;
use super::index::ChannelSidebar;
use crate::store::{posts, channels, published_posts};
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
    let mut channel_specific_fields: std::collections::HashMap<String, std::collections::HashMap<String, String>> = std::collections::HashMap::new();
    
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
            field_name if field_name.starts_with("channel_") && field_name.contains("_") => {
                // Parse channel-specific fields: channel_{channelId}_{fieldName}
                // Examples: channel_123_tags, channel_123_visibility, channel_123_spoiler_text
                let parts: Vec<&str> = field_name.split('_').collect();
                if parts.len() >= 3 {
                    let channel_id = parts[1].to_string();
                    let field_name = parts[2..].join("_"); // Handle multi-part field names
                    
                    let value = String::from_utf8(field_data.to_vec())
                        .map_err(|e| AppError::validation(&format!("Invalid UTF-8 in {}: {}", field_name, e)))?;
                    
                    if !value.trim().is_empty() {
                        channel_specific_fields
                            .entry(channel_id)
                            .or_default()
                            .insert(field_name, value);
                    }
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
    
    // Convert channel_specific_fields HashMap to JSON values
    let channel_specific_data: std::collections::HashMap<String, serde_json::Value> = channel_specific_fields
        .into_iter()
        .map(|(channel_id, fields)| {
            let json_map: serde_json::Map<String, serde_json::Value> = fields
                .into_iter()
                .map(|(k, v)| (k, serde_json::Value::String(v)))
                .collect();
            let json_value: serde_json::Value = json_map.into();
            (channel_id, json_value)
        })
        .collect();
    
    Ok(PostFormData {
        caption,
        tags,
        location,
        channels,
        channel_specific_data,
        schedule_type,
        schedule_time,
        media_url,
        media_type,
        action,
        media_asset_id,
    })
}

pub struct ChannelError {
    #[allow(dead_code)]
    pub channel_id: String,
    pub channel_name: String,
    pub error_message: String,
    pub retry_count: i64,
    pub max_retries: i64,
    #[allow(dead_code)]
    pub next_retry_at: Option<u64>,
}

pub struct PostDisplay {
    pub post: Post,
    pub channels: Vec<ChannelSidebar>,
    pub scheduled_time: Option<u64>,
    pub channel_errors: Vec<ChannelError>,
}

#[derive(Template)]
#[template(path = "pages/admin/posts/index.html.j2")]
pub struct PostsIndexTemplate {
    pub channels: Vec<ChannelSidebar>,
    pub new_channel_url: String,
    pub manage_channels_url: String,
    pub all_posts: Vec<PostDisplay>,
}

/// Channel info with type and character limit for UI
#[derive(Clone, serde::Serialize)]
pub struct ChannelInfo {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub channel_type: String,
    pub character_limit: Option<usize>,
}

#[derive(Template)]
#[template(path = "pages/admin/posts/new.html.j2")]
pub struct PostNewTemplate {
    pub channels: Vec<ChannelSidebar>,
    pub new_channel_url: String,
    pub manage_channels_url: String,
    pub available_channels: Vec<ChannelSidebar>,
    pub channel_info_json: String, // JSON string for JavaScript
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
    pub channel_info_json: String, // JSON string for JavaScript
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
    
    pub fn channel_errors(&self) -> &[ChannelError] {
        self.post.as_ref().map(|p| p.channel_errors.as_slice()).unwrap_or(&[])
    }
    
    pub fn has_errors(&self) -> bool {
        self.post.as_ref().map(|p| !p.channel_errors.is_empty()).unwrap_or(false)
    }
}

pub async fn posts_index(
    context: HandlerContext,
) -> Result<impl IntoResponse, AppError> {
    // Fetch all posts for user
    let posts_data = posts::list_scheduled_posts(&context.state.pool, &context.user_id).await?;
    
    // Fetch all channels for error mapping
    let all_channels = channels::list_channels(&context.state.pool, &context.user_id).await?;
    let channel_map: std::collections::HashMap<String, String> = all_channels
        .into_iter()
        .map(|ch| (ch.id.clone(), ch.name))
        .collect();
    
    // Fetch errors for all posts
    let mut all_posts: Vec<PostDisplay> = Vec::new();
    for (post, channels, scheduled_time) in posts_data {
        let channel_sidebars: Vec<ChannelSidebar> = channels
            .iter()
            .map(|ch| {
                let channel_id = ch.id.clone();
                ChannelSidebar {
                    id: channel_id.clone(),
                    name: ch.name.clone(),
                    url: format!("/admin/channels/{}", channel_id),
                    icon: ch.channel_type.icon_class().to_string(),
                    active: false,
                }
            })
            .collect();
        
        // Fetch errors for this post
        let channel_errors = match published_posts::get_failed_posts_for_post(
            &context.state.pool,
            &post.id,
            &context.user_id,
        ).await {
            Ok(failed_posts) => {
                failed_posts
                    .into_iter()
                    .map(|pp| {
                        let channel_name = channel_map.get(&pp.channel_id)
                            .cloned()
                            .unwrap_or_else(|| pp.channel_id.clone());
                        ChannelError {
                            channel_id: pp.channel_id,
                            channel_name,
                            error_message: pp.error_message.unwrap_or_else(|| "Unknown error".to_string()),
                            retry_count: pp.retry_count,
                            max_retries: pp.max_retries,
                            next_retry_at: pp.next_retry_at,
                        }
                    })
                    .collect()
            }
            Err(e) => {
                tracing::warn!(?e, "Failed to fetch errors for post {}", post.id);
                Vec::new()
            }
        };
        
        all_posts.push(PostDisplay {
            post,
            channels: channel_sidebars,
            scheduled_time,
            channel_errors,
        });
    }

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
        .iter()
        .map(|ch| ChannelSidebar {
            id: ch.id.clone(),
            name: ch.name.clone(),
            url: format!("/admin/channels/{}", ch.id),
            icon: ch.channel_type.icon_class().to_string(),
            active: false,
        })
        .collect();

    // Create channel info with type and character limits for JavaScript
    let channel_info: Vec<ChannelInfo> = user_channels
        .iter()
        .map(|ch| ChannelInfo {
            id: ch.id.clone(),
            name: ch.name.clone(),
            icon: ch.channel_type.icon_class().to_string(),
            channel_type: ch.channel_type.as_str().to_string(),
            character_limit: ch.channel_type.character_limit(),
        })
        .collect();
    
    let channel_info_json = serde_json::to_string(&channel_info)
        .map_err(|e| AppError::internal(&format!("Failed to serialize channel info: {}", e)))?
        .replace("</", "<\\u002f"); // Prevent </script> break-out when embedded in HTML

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
        channel_info_json,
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
    // Fetch post from database
    let post_opt = posts::get_post(&context.state.pool, &post_id, &context.user_id).await?;
    let post_channels = posts::get_post_channels(&context.state.pool, &post_id, &context.user_id).await?;
    
    let selected_channel_ids: Vec<String> = post_channels.iter().map(|pc| pc.channel_id.clone()).collect();
    
    // Fetch channels for the post
    let post_channels = if let Some(ref post) = post_opt {
        posts::get_post_channels(&context.state.pool, &post.id, &context.user_id).await?
    } else {
        Vec::new()
    };
    
    // Get channel names
    let all_channels = channels::list_channels(&context.state.pool, &context.user_id).await?;
    let channel_map: std::collections::HashMap<String, String> = all_channels
        .iter()
        .map(|ch| (ch.id.clone(), ch.name.clone()))
        .collect();
    
    // Fetch errors for the post
    let channel_errors = if let Some(ref post) = post_opt {
        match published_posts::get_failed_posts_for_post(
            &context.state.pool,
            &post.id,
            &context.user_id,
        ).await {
            Ok(failed_posts) => {
                failed_posts
                    .into_iter()
                    .map(|pp| {
                        let channel_name = channel_map.get(&pp.channel_id)
                            .cloned()
                            .unwrap_or_else(|| pp.channel_id.clone());
                        ChannelError {
                            channel_id: pp.channel_id,
                            channel_name,
                            error_message: pp.error_message.unwrap_or_else(|| "Unknown error".to_string()),
                            retry_count: pp.retry_count,
                            max_retries: pp.max_retries,
                            next_retry_at: pp.next_retry_at,
                        }
                    })
                    .collect()
            }
            Err(e) => {
                tracing::warn!(?e, "Failed to fetch errors for post");
                Vec::new()
            }
        }
    } else {
        Vec::new()
    };
    
    let post_display = post_opt.map(|post| {
        let channel_sidebars: Vec<ChannelSidebar> = post_channels
            .iter()
            .filter_map(|pc| {
                all_channels.iter().find(|ch| ch.id == pc.channel_id).map(|ch| {
                    ChannelSidebar {
                        id: ch.id.clone(),
                        name: ch.name.clone(),
                        url: format!("/admin/channels/{}", ch.id),
                        icon: ch.channel_type.icon_class().to_string(),
                        active: false,
                    }
                })
            })
            .collect();
        
        PostDisplay {
            post,
            channels: channel_sidebars,
            scheduled_time: None, // TODO: Fetch scheduled time
            channel_errors,
        }
    });
    
    let user_channels = channels::list_channels(&context.state.pool, &context.user_id).await?;
    
    let available_channels: Vec<ChannelSidebar> = user_channels
        .iter()
        .map(|ch| ChannelSidebar {
            id: ch.id.clone(),
            name: ch.name.clone(),
            url: format!("/admin/channels/{}", ch.id),
            icon: ch.channel_type.icon_class().to_string(),
            active: false,
        })
        .collect();
    
    // Create channel info with type and character limits for JavaScript
    let channel_info: Vec<ChannelInfo> = user_channels
        .iter()
        .map(|ch| ChannelInfo {
            id: ch.id.clone(),
            name: ch.name.clone(),
            icon: ch.channel_type.icon_class().to_string(),
            channel_type: ch.channel_type.as_str().to_string(),
            character_limit: ch.channel_type.character_limit(),
        })
        .collect();
    
    let channel_info_json = serde_json::to_string(&channel_info)
        .map_err(|e| AppError::internal(&format!("Failed to serialize channel info: {}", e)))?
        .replace("</", "<\\u002f"); // Prevent </script> break-out when embedded in HTML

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
        channel_info_json,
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

/// POST /admin/posts/{id}/publish - Publish Now button; schedules for immediate publishing
pub async fn post_publish_now(
    context: HandlerContext,
    Path(post_id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    posts::schedule_post_now(&context.state.pool, &post_id, &context.user_id)
        .await
        .map_err(|e| AppError::validation(&format!("Failed to schedule post: {}", e)))?;

    // Trigger immediate publish (don't wait for scheduler's 60-second interval)
    if let Err(e) = crate::services::scheduler::process_due_posts(&context.state.pool).await {
        tracing::error!(?e, "Failed to publish post immediately");
        // Still redirect - post is scheduled, scheduler will retry
    }

    Ok(Redirect::to("/admin/posts/manage"))
}

// ============================================================================
// Bulk Operations Handlers
// ============================================================================

use serde::{Deserialize, Deserializer};

/// Deserialize post_ids from form data - handles both single value and array.
/// When one post is selected, form sends "post_ids[]=id"; when multiple, "post_ids[]=id1&post_ids[]=id2".
fn deserialize_post_ids<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: Deserializer<'de>,
{
    use serde::de::{self, Visitor};
    use std::fmt;

    struct PostIdsVisitor;

    impl<'de> Visitor<'de> for PostIdsVisitor {
        type Value = Vec<String>;

        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            formatter.write_str("a string or sequence of strings")
        }

        fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            Ok(vec![v.to_string()])
        }

        fn visit_string<E>(self, v: String) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            Ok(vec![v])
        }

        fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
        where
            A: de::SeqAccess<'de>,
        {
            let mut vec = Vec::new();
            while let Some(s) = seq.next_element::<String>()? {
                vec.push(s);
            }
            Ok(vec)
        }
    }

    deserializer.deserialize_any(PostIdsVisitor)
}

#[derive(Deserialize)]
pub struct BulkDeleteForm {
    #[serde(rename = "post_ids[]", deserialize_with = "deserialize_post_ids")]
    pub post_ids: Vec<String>,
}

#[derive(Deserialize)]
pub struct BulkStatusUpdateForm {
    #[serde(rename = "post_ids[]", deserialize_with = "deserialize_post_ids")]
    pub post_ids: Vec<String>,
    pub status: String,
}

#[derive(Deserialize)]
pub struct BulkScheduleForm {
    #[serde(rename = "post_ids[]", deserialize_with = "deserialize_post_ids")]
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

