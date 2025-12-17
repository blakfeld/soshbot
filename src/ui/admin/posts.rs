use axum::{
    extract::{Path, Extension, Multipart, Request},
    http::StatusCode,
    response::{Html, IntoResponse, Redirect},
};
use tracing::{error, warn, info};
use askama::Template;
use sqlx::SqlitePool;
use crate::ui::admin::index::ChannelSidebar;
use crate::store::{posts, channels, media_assets};
use crate::types::Post;
use crate::auth::get_user_id_from_request;
use crate::media_processing::{process_image, get_mime_type_from_filename, is_image, validate_file_size, validate_file_type, calculate_file_hash};
use std::time::{SystemTime, UNIX_EPOCH};
use std::path::Path as StdPath;
use tokio::fs;
use tokio::io::AsyncWriteExt;

pub struct PostFormData {
    pub caption: String,
    pub tags: Option<String>,
    pub location: Option<String>,
    pub channels: Vec<String>,
    pub schedule_type: String,
    pub schedule_time: Option<String>,
    pub media_url: Option<String>,
    pub media_type: String,
    pub action: Option<String>, // "save_draft" or "schedule"
    pub media_asset_id: Option<String>, // If provided, use existing media asset
}

async fn parse_multipart_form(mut multipart: Multipart) -> Result<PostFormData, String> {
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
    
    while let Some(field) = multipart.next_field().await.map_err(|e| format!("Failed to read multipart field: {}", e))? {
        let field_name = field.name().unwrap_or("").to_string();
        
        // For file fields, get file_name before reading bytes (which consumes the field)
        let is_media_field = field_name == "media";
        let file_name_opt = if is_media_field {
            field.file_name().map(|s| s.to_string())
        } else {
            None
        };
        
        let field_data = field.bytes().await.map_err(|e| format!("Failed to read field data: {}", e))?;
        
        match field_name.as_str() {
            "caption" => {
                caption = String::from_utf8(field_data.to_vec())
                    .map_err(|e| format!("Invalid UTF-8 in caption: {}", e))?;
            }
            "tags" => {
                let tags_str = String::from_utf8(field_data.to_vec())
                    .map_err(|e| format!("Invalid UTF-8 in tags: {}", e))?;
                if !tags_str.is_empty() {
                    tags = Some(tags_str);
                }
            }
            "location" => {
                let location_str = String::from_utf8(field_data.to_vec())
                    .map_err(|e| format!("Invalid UTF-8 in location: {}", e))?;
                if !location_str.is_empty() {
                    location = Some(location_str);
                }
            }
            "channels[]" => {
                let channel_id = String::from_utf8(field_data.to_vec())
                    .map_err(|e| format!("Invalid UTF-8 in channel: {}", e))?;
                if !channel_id.is_empty() {
                    channels.push(channel_id);
                }
            }
            "schedule_type" => {
                schedule_type = String::from_utf8(field_data.to_vec())
                    .map_err(|e| format!("Invalid UTF-8 in schedule_type: {}", e))?;
            }
            "schedule_time" => {
                let time_str = String::from_utf8(field_data.to_vec())
                    .map_err(|e| format!("Invalid UTF-8 in schedule_time: {}", e))?;
                if !time_str.is_empty() {
                    schedule_time = Some(time_str);
                }
            }
            "action" => {
                let action_str = String::from_utf8(field_data.to_vec())
                    .map_err(|e| format!("Invalid UTF-8 in action: {}", e))?;
                if !action_str.is_empty() {
                    action = Some(action_str);
                }
            }
            "media_asset_id" => {
                let asset_id = String::from_utf8(field_data.to_vec())
                    .map_err(|e| format!("Invalid UTF-8 in media_asset_id: {}", e))?;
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
                    let upload_path = StdPath::new("static/uploads").join(&new_filename);
                    
                    // Create uploads directory if it doesn't exist
                    if let Some(parent) = upload_path.parent() {
                        fs::create_dir_all(parent).await
                            .map_err(|e| format!("Failed to create uploads directory: {}", e))?;
                    }
                    
                    // Save file
                    let mut file = fs::File::create(&upload_path).await
                        .map_err(|e| format!("Failed to create file: {}", e))?;
                    file.write_all(&field_data).await
                        .map_err(|e| format!("Failed to write file: {}", e))?;
                    
                    // Generate URL path
                    media_url = Some(format!("/static/uploads/{}", new_filename));
                    info!("Uploaded file: {} -> {}", file_name, upload_path.display());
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
    pub has_config: bool,
}

#[derive(Template)]
#[template(path = "pages/admin/posts/index.html.j2")]
pub struct PostsIndexTemplate {
    pub title: String,
    pub channels: Vec<ChannelSidebar>,
    pub new_channel_url: String,
    pub manage_channels_url: String,
    pub all_posts: Vec<PostDisplay>,
}

#[derive(Template)]
#[template(path = "pages/admin/posts/new.html.j2")]
pub struct PostNewTemplate {
    pub title: String,
    pub channels: Vec<ChannelSidebar>,
    pub new_channel_url: String,
    pub manage_channels_url: String,
    pub available_channels: Vec<ChannelSidebar>,
}

#[derive(Template)]
#[template(path = "pages/admin/posts/edit.html.j2")]
pub struct PostEditTemplate {
    pub title: String,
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

pub async fn posts_index(Extension(pool): Extension<SqlitePool>, request: Request) -> impl IntoResponse {
    // Get user_id from request extensions
    let user_id = match get_user_id_from_request(&request) {
        Some(id) => id,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                "Unauthorized",
            )
                .into_response();
        }
    };

    // Fetch all posts for user
    let posts_result = posts::list_scheduled_posts(&pool, &user_id).await;
    let all_posts: Vec<PostDisplay> = match posts_result {
        Ok(posts_data) => {
            posts_data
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
                        has_config: true, // TODO: Determine if post has config
                    }
                })
                .collect()
        }
        Err(e) => {
            error!(?e, "Failed to fetch posts");
            Vec::new()
        }
    };

    let template = PostsIndexTemplate {
        title: "Manage Posts".to_string(),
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

    match template.render() {
        Ok(body) => Html(body).into_response(),
        Err(err) => {
            error!(?err, "failed to render posts index template");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
            )
                .into_response()
        }
    }
}

pub async fn post_new(Extension(pool): Extension<SqlitePool>, request: Request) -> impl IntoResponse {
    // Get user_id from request extensions
    let user_id = match get_user_id_from_request(&request) {
        Some(id) => id,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                "Unauthorized",
            )
                .into_response();
        }
    };

    // Fetch available channels for user
    let user_channels = channels::list_channels(&pool, &user_id).await.unwrap_or_default();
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
        title: "New Post".to_string(),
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

    match template.render() {
        Ok(body) => Html(body).into_response(),
        Err(err) => {
            error!(?err, "failed to render post new template");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
            )
                .into_response()
        }
    }
}

pub async fn post_create(
    Extension(pool): Extension<SqlitePool>,
    Extension(user_id): Extension<String>,
    multipart: Multipart,
) -> impl IntoResponse {
    // Parse multipart form data
    let form = match parse_multipart_form(multipart).await {
        Ok(f) => f,
        Err(e) => {
            error!("Failed to parse form: {}", e);
            return (
                StatusCode::BAD_REQUEST,
                format!("Invalid form data: {}", e),
            )
                .into_response();
        }
    };
    
    // Generate post ID and timestamps
    let post_id = format!("post_{}", SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos());
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    
    // Parse tags from comma-separated string
    let tags: Vec<String> = form.tags
        .as_ref()
        .map(|s| s.split(',').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect())
        .unwrap_or_default();
    
    // Parse schedule_time if provided
    let schedule_time = match (&form.schedule_type[..], &form.schedule_time) {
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
            Some(now + 3600)
        }
        _ => None, // "now" or invalid
    };
    
    // Build channel-specific data from form
    // TODO: Extract channel-specific fields from form (e.g., channel_2_tags)
    let channel_specific_data = Vec::new();
    
    // Determine post status based on action and schedule_time
    let post_status = if let Some(ref action_value) = form.action {
        if action_value == "save_draft" {
            crate::types::PostStatus::Draft
        } else if schedule_time.is_some() {
            crate::types::PostStatus::Scheduled
        } else {
            crate::types::PostStatus::Draft
        }
    } else if schedule_time.is_some() {
        crate::types::PostStatus::Scheduled
    } else {
        crate::types::PostStatus::Draft
    };
    
    // Handle media asset linking - do this before creating post to avoid borrow issues
    let media_url_clone = form.media_url.clone();
    let media_asset_id_to_link = if let Some(ref asset_id) = form.media_asset_id {
        // Use existing media asset
        Some(asset_id.clone())
    } else if let Some(ref media_url) = &media_url_clone {
        // New upload - check if we should create a media asset
        // For now, we'll create media assets for new uploads
        // TODO: Check for duplicate files by hash
        if media_url.starts_with("/static/uploads/") {
            // Extract filename from URL
            let stored_filename = media_url.strip_prefix("/static/uploads/").unwrap_or(media_url);
            
            // Check if media asset already exists
            match media_assets::get_media_by_filename(&pool, stored_filename, &user_id).await {
                Ok(Some(existing_asset)) => {
                    Some(existing_asset.id)
                }
                Ok(None) => {
                    // Create new media asset from uploaded file
                    let file_path = StdPath::new("static/uploads").join(stored_filename);
                    if !file_path.exists() {
                        None
                    } else {
                        // Read file to calculate hash
                        let file_data_opt = match fs::read(&file_path).await {
                            Ok(data) if !data.is_empty() => Some(data),
                            _ => {
                                warn!("Failed to read file or file is empty");
                                None
                            }
                        };
                        
                        match file_data_opt {
                            Some(file_data) => {
                                let file_hash = calculate_file_hash(&file_data);
                            
                            // Check for duplicate by hash
                            match media_assets::get_media_by_hash(&pool, &file_hash, &user_id).await {
                                Ok(Some(existing_asset)) => {
                                    // Duplicate found - reuse existing
                                    Some(existing_asset.id)
                                }
                                Ok(None) => {
                                    // New file - create asset
                                    let mime_type = get_mime_type_from_filename(stored_filename);
                                    let file_size = file_data.len() as u64;
                                    
                                    let (width, height, thumbnail_path) = if is_image(&mime_type) {
                                        let thumbnail_dir = StdPath::new("static/uploads/thumbnails");
                                        match process_image(&file_path, thumbnail_dir).await {
                                            Ok((w, h, thumb)) => (Some(w), Some(h), thumb),
                                            Err(e) => {
                                                warn!("Failed to process image: {}", e);
                                                (None, None, None)
                                            }
                                        }
                                    } else {
                                        (None, None, None)
                                    };
                                    
                                    let asset_id = format!("media_{}", now);
                                    let asset = crate::types::MediaAsset {
                                        id: asset_id.clone(),
                                        user_id: user_id.clone(),
                                        filename: stored_filename.to_string(),
                                        stored_filename: stored_filename.to_string(),
                                        file_path: media_url.clone(),
                                        file_size,
                                        mime_type,
                                        width,
                                        height,
                                        duration: None,
                                        thumbnail_path,
                                        file_hash: Some(file_hash),
                                        tags: vec![],
                                        created_at: now,
                                        updated_at: now,
                                        deleted_at: None,
                                    };
                                    
                                    if media_assets::create_media_asset(&pool, asset).await.is_ok() {
                                        Some(asset_id)
                                    } else {
                                        None
                                    }
                                }
                                Err(_) => None,
                            }
                            }
                            None => None,
                        }
                    }
                }
                Err(_) => None,
            }
        } else {
            None
        }
    } else {
        None
    };
    
    // Create post
    let post = Post {
        id: post_id.clone(),
        user_id: user_id.clone(),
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
    match posts::create_post(&pool, post, form.channels, channel_specific_data, schedule_time).await {
        Ok(_) => {
            // Link post to media asset if we have one
            if let Some(asset_id) = media_asset_id_to_link {
                if let Err(e) = media_assets::link_post_to_media_asset(&pool, &post_id, &asset_id).await {
                    warn!("Failed to link post to media asset: {}", e);
                    // Don't fail the post creation if linking fails
                }
            }
            
            Redirect::to("/admin/posts/manage").into_response()
        }
        Err(e) => {
            error!(?e, "Failed to create post");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to create post",
            )
                .into_response()
        }
    }
}

pub async fn post_edit(
    Extension(pool): Extension<SqlitePool>,
    Path(post_id): Path<String>,
    request: Request,
) -> impl IntoResponse {
    // Get user_id from request extensions
    let user_id = match get_user_id_from_request(&request) {
        Some(id) => id,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                "Unauthorized",
            )
                .into_response();
        }
    };

    // Fetch post from database
    let post_result = posts::get_post(&pool, &post_id, &user_id).await;
    let post_channels_result = posts::get_post_channels(&pool, &post_id, &user_id).await;
    
    let (post_opt, selected_channel_ids) = match (post_result, post_channels_result) {
        (Ok(Some(post)), Ok(channels)) => {
            let selected_ids: Vec<String> = channels.iter().map(|pc| pc.channel_id.clone()).collect();
            (Some(post), selected_ids)
        }
        (Ok(None), _) => {
            warn!("Post not found: {}", post_id);
            (None, Vec::new())
        }
        (Err(e), _) => {
            error!(?e, "Failed to fetch post");
            (None, Vec::new())
        }
        (_, Err(e)) => {
            error!(?e, "Failed to fetch post channels");
            (None, Vec::new())
        }
    };
    
    let post_display = post_opt.map(|post| {
        // TODO: Fetch actual channels and convert to ChannelSidebar
        let channels = Vec::new();
        PostDisplay {
            post,
            channels,
            scheduled_time: None, // TODO: Fetch scheduled time
            has_config: true,
        }
    });
    
    let template = PostEditTemplate {
        title: "Edit Post".to_string(),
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
        available_channels: {
            // Fetch available channels for user
            channels::list_channels(&pool, &user_id).await
                .unwrap_or_default()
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
                .collect()
        },
    };

    match template.render() {
        Ok(body) => Html(body).into_response(),
        Err(err) => {
            error!(?err, "failed to render post edit template");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
            )
                .into_response()
        }
    }
}

pub async fn post_update(
    Extension(pool): Extension<SqlitePool>,
    Path(post_id): Path<String>,
    Extension(user_id): Extension<String>,
    multipart: Multipart,
) -> impl IntoResponse {
    // Parse multipart form data
    let form = match parse_multipart_form(multipart).await {
        Ok(f) => f,
        Err(e) => {
            error!("Failed to parse form: {}", e);
            return (
                StatusCode::BAD_REQUEST,
                format!("Invalid form data: {}", e),
            )
                .into_response();
        }
    };
    
    // Get existing post
    let existing_post = match posts::get_post(&pool, &post_id, &user_id).await {
        Ok(Some(post)) => post,
        Ok(None) => {
            warn!("Post not found: {}", post_id);
            return (
                StatusCode::NOT_FOUND,
                "Post not found",
            )
                .into_response();
        }
        Err(e) => {
            error!(?e, "Failed to fetch post");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to fetch post",
            )
                .into_response();
        }
    };
    
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    
    // Parse tags from comma-separated string
    let tags: Vec<String> = form.tags
        .as_ref()
        .map(|s| s.split(',').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect())
        .unwrap_or_default();
    
    // Parse schedule_time if provided
    let schedule_time = match (&form.schedule_type[..], &form.schedule_time) {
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
            // TODO: Calculate next queue time
            Some(now + 3600)
        }
        _ => None,
    };
    
    // Build channel-specific data from form
    let channel_specific_data = Vec::new();
    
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
    let post_status = if let Some(ref action_value) = form.action {
        if action_value == "save_draft" {
            crate::types::PostStatus::Draft
        } else if schedule_time.is_some() {
            crate::types::PostStatus::Scheduled
        } else {
            existing_post.status // Keep existing if no schedule time and not explicitly saving as draft
        }
    } else if schedule_time.is_some() {
        crate::types::PostStatus::Scheduled
    } else {
        existing_post.status // Keep existing status
    };
    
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
    match posts::update_post(&pool, updated_post, form.channels, channel_specific_data, schedule_time, &user_id).await {
        Ok(_) => {
            Redirect::to("/admin/posts/manage").into_response()
        }
        Err(e) => {
            error!(?e, "Failed to update post");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to update post",
            )
                .into_response()
        }
    }
}

pub async fn post_delete(
    Extension(pool): Extension<SqlitePool>,
    Path(post_id): Path<String>,
    request: Request,
) -> impl IntoResponse {
    // Get user_id from request extensions
    let user_id = match get_user_id_from_request(&request) {
        Some(id) => id,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                "Unauthorized",
            )
                .into_response();
        }
    };

    // Delete the post
    match posts::delete_post(&pool, &post_id, &user_id).await {
        Ok(_) => {
            Redirect::to("/admin/posts/manage").into_response()
        }
        Err(e) => {
            error!(?e, "Failed to delete post");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to delete post",
            )
                .into_response()
        }
    }
}

