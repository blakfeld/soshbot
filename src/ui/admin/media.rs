use axum::{
    extract::{Extension, Multipart, Path, Query, Request},
    http::StatusCode,
    response::{Html, IntoResponse, Json, Redirect},
};
use tracing::{error, info, warn};
use askama::Template;
use sqlx::SqlitePool;
use crate::ui::admin::index::ChannelSidebar;
use crate::store::{media_assets, channels};
use crate::types::MediaAsset;
use crate::auth::get_user_id_from_request;
use crate::media_processing::{process_image, get_mime_type_from_filename, is_image, validate_file_size, validate_file_type, calculate_file_hash};
use serde::Deserialize;
use std::time::{SystemTime, UNIX_EPOCH};
use std::path::Path as StdPath;
use tokio::fs;
use tokio::io::AsyncWriteExt;

#[derive(Template)]
#[template(path = "pages/admin/media/index.html.j2")]
pub struct MediaIndexTemplate {
    pub title: String,
    pub channels: Vec<ChannelSidebar>,
    pub new_channel_url: String,
    pub manage_channels_url: String,
    pub media_assets: Vec<MediaAssetDisplay>,
    pub current_filter: Option<String>,
}

pub struct MediaAssetDisplay {
    pub asset: MediaAsset,
    pub reference_count: i64,
}

#[derive(Deserialize)]
pub struct MediaQuery {
    mime_type: Option<String>,
    tag: Option<String>,
}

/// Media library index page
pub async fn media_index(
    Extension(pool): Extension<SqlitePool>,
    Query(params): Query<MediaQuery>,
    request: Request,
) -> impl IntoResponse {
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

    // Get channels for sidebar
    let channels_result = channels::list_channels(&pool, &user_id).await;
    let all_channels = channels_result.unwrap_or_default();
    let channel_sidebars: Vec<ChannelSidebar> = all_channels
        .iter()
        .map(|ch| ChannelSidebar {
            id: ch.id.clone(),
            name: ch.name.clone(),
            url: format!("/admin/channels/{}", ch.id),
            icon: "bi-instagram".to_string(),
            active: false,
        })
        .collect();

    // Build filters
    let filters = media_assets::MediaAssetFilters {
        mime_type: params.mime_type.clone(),
        tag: params.tag.clone(),
        ..Default::default()
    };

    // Get media assets
    let assets_result = media_assets::list_media_assets(
        &pool,
        &user_id,
        Some(50),
        Some(0),
        Some(filters),
    ).await;

    let assets = assets_result.unwrap_or_default();

    // Get reference counts for each asset
    let mut display_assets = Vec::new();
    for asset in assets {
        let ref_count = media_assets::get_media_asset_reference_count(&pool, &asset.id)
            .await
            .unwrap_or(0);
        display_assets.push(MediaAssetDisplay {
            asset,
            reference_count: ref_count,
        });
    }

    let template = MediaIndexTemplate {
        title: "Media Library".to_string(),
        channels: channel_sidebars,
        new_channel_url: "/admin/channels/new".to_string(),
        manage_channels_url: "/admin/channels/manage".to_string(),
        media_assets: display_assets,
        current_filter: params.mime_type,
    };

    Html(template.render().unwrap()).into_response()
}

/// Upload new media asset
pub async fn media_upload(
    Extension(pool): Extension<SqlitePool>,
    Extension(user_id): Extension<String>,
    mut multipart: Multipart,
) -> impl IntoResponse {
    let mut file_data: Option<(String, Vec<u8>)> = None;

    // Parse multipart form
    while let Some(field) = multipart.next_field().await.ok().flatten() {
        let field_name = field.name().unwrap_or("").to_string();
        
        if field_name == "file" {
            let file_name = field.file_name()
                .unwrap_or("upload")
                .to_string();
            
            let data = match field.bytes().await {
                Ok(bytes) => bytes.to_vec(),
                Err(e) => {
                    error!("Failed to read file data: {}", e);
                    return (
                        StatusCode::BAD_REQUEST,
                        "Failed to read file",
                    )
                        .into_response();
                }
            };

            // Validate file size
            if let Err(e) = validate_file_size(data.len() as u64) {
                return (
                    StatusCode::BAD_REQUEST,
                    format!("{}", e),
                )
                    .into_response();
            }

            // Get MIME type
            let mime_type = get_mime_type_from_filename(&file_name);
            
            // Validate file type
            if let Err(e) = validate_file_type(&mime_type) {
                return (
                    StatusCode::BAD_REQUEST,
                    format!("{}", e),
                )
                    .into_response();
            }

            // Calculate file hash for duplicate detection
            let file_hash = calculate_file_hash(&data);
            
            // Check for duplicate
            if let Ok(Some(existing_asset)) = media_assets::get_media_by_hash(&pool, &file_hash, &user_id).await {
                // Duplicate found - return existing asset info
                info!("Duplicate file detected, reusing existing media asset: {}", existing_asset.id);
                return Redirect::to("/admin/media").into_response();
            }

            file_data = Some((file_name, data));
            break;
        }
    }

    let (original_filename, file_data) = match file_data {
        Some((name, data)) => (name, data),
        None => {
            return (
                StatusCode::BAD_REQUEST,
                "No file provided",
            )
                .into_response();
        }
    };

    // Generate unique filename
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let stored_filename = format!("{}_{}", timestamp, original_filename);
    let file_path_str = format!("static/uploads/{}", stored_filename);
    let file_path = StdPath::new(&file_path_str);

    // Create uploads directory if it doesn't exist
    if let Some(parent) = file_path.parent() {
        if let Err(e) = fs::create_dir_all(parent).await {
            error!("Failed to create uploads directory: {}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to create uploads directory",
            )
                .into_response();
        }
    }

    // Save file
    let mut file = match fs::File::create(&file_path).await {
        Ok(f) => f,
        Err(e) => {
            error!("Failed to create file: {}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to create file",
            )
                .into_response();
        }
    };
    
    if let Err(e) = file.write_all(&file_data).await {
        error!("Failed to save file: {}", e);
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to save file",
        )
            .into_response();
    }

    let mime_type = get_mime_type_from_filename(&original_filename);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();

    // Process image to get dimensions and generate thumbnail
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

    // Calculate file hash
    let file_hash = calculate_file_hash(&file_data);
    
    // Create media asset record
    let asset_id = format!("media_{}", timestamp);
    let asset = MediaAsset {
        id: asset_id.clone(),
        user_id: user_id.clone(),
        filename: original_filename.clone(),
        stored_filename: stored_filename.clone(),
        file_path: format!("/static/uploads/{}", stored_filename),
        file_size: file_data.len() as u64,
        mime_type,
        width,
        height,
        duration: None, // TODO: Extract video duration
        thumbnail_path,
        file_hash: Some(file_hash),
        tags: vec![],
        created_at: now,
        updated_at: now,
        deleted_at: None,
    };

    match media_assets::create_media_asset(&pool, asset).await {
        Ok(_) => {
            info!("Created media asset: {}", asset_id);
            Redirect::to("/admin/media").into_response()
        }
        Err(e) => {
            error!("Failed to create media asset: {}", e);
            // Clean up file
            let _ = fs::remove_file(&file_path).await;
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to create media asset",
            )
                .into_response()
        }
    }
}

/// Delete media asset
pub async fn media_delete(
    Extension(pool): Extension<SqlitePool>,
    Path(id): Path<String>,
    request: Request,
) -> impl IntoResponse {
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

    // Verify ownership
    let _asset = match media_assets::get_media_asset(&pool, &id, &user_id).await {
        Ok(Some(a)) => a,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                "Media asset not found",
            )
                .into_response();
        }
        Err(e) => {
            error!("Failed to get media asset: {}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to get media asset",
            )
                .into_response();
        }
    };

    // Check reference count
    let ref_count = media_assets::get_media_asset_reference_count(&pool, &id)
        .await
        .unwrap_or(0);
    
    if ref_count > 0 {
        return (
            StatusCode::BAD_REQUEST,
            format!("Cannot delete media asset: it is used by {} post(s)", ref_count),
        )
            .into_response();
    }

    // Soft delete
    if let Err(e) = media_assets::delete_media_asset(&pool, &id, &user_id).await {
        error!("Failed to delete media asset: {}", e);
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to delete media asset",
        )
            .into_response();
    }

    // Optionally delete file (for now, we'll keep it for safety)
    // TODO: Add cleanup job for orphaned files

    Redirect::to("/admin/media").into_response()
}

/// Update media asset (tags)
pub async fn media_update(
    Extension(pool): Extension<SqlitePool>,
    Extension(user_id): Extension<String>,
    Path(id): Path<String>,
    form: axum::extract::Form<MediaUpdateForm>,
) -> impl IntoResponse {

    // Verify ownership
    if media_assets::get_media_asset(&pool, &id, &user_id).await
        .unwrap_or(None)
        .is_none()
    {
        return (
            StatusCode::NOT_FOUND,
            "Media asset not found",
        )
            .into_response();
    }

    // Parse tags
    let tags: Vec<String> = form.tags
        .split(',')
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect();

    if let Err(e) = media_assets::update_media_asset(&pool, &id, &user_id, Some(tags), None).await {
        error!("Failed to update media asset: {}", e);
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to update media asset",
        )
            .into_response();
    }

    Redirect::to("/admin/media").into_response()
}

#[derive(Deserialize)]
pub struct MediaUpdateForm {
    tags: String,
}

/// Get media assets as JSON (for API/JS consumption)
pub async fn media_list_json(
    Extension(pool): Extension<SqlitePool>,
    Extension(user_id): Extension<String>,
    Query(params): Query<MediaQuery>,
) -> impl IntoResponse {
    let filters = media_assets::MediaAssetFilters {
        mime_type: params.mime_type.clone(),
        tag: params.tag.clone(),
        ..Default::default()
    };

    let assets_result = media_assets::list_media_assets(
        &pool,
        &user_id,
        Some(50),
        Some(0),
        Some(filters),
    ).await;

    match assets_result {
        Ok(assets) => {
            let display_assets: Vec<serde_json::Value> = assets
                .into_iter()
                .map(|asset| {
                    serde_json::json!({
                        "id": asset.id,
                        "filename": asset.filename,
                        "file_path": asset.file_path,
                        "thumbnail_path": asset.thumbnail_path,
                        "mime_type": asset.mime_type,
                        "width": asset.width,
                        "height": asset.height,
                    })
                })
                .collect();
            Json(display_assets).into_response()
        }
        Err(e) => {
            error!("Failed to list media assets: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Failed to load media assets"})),
            )
                .into_response()
        }
    }
}

