use axum::{
    extract::{Multipart, Path, Query},
    response::{Html, IntoResponse, Json, Redirect},
};
use askama::Template;
use super::index::ChannelSidebar;
use crate::store::{media_assets, channels};
use crate::types::MediaAsset;
use crate::http::context::HandlerContext;
use crate::http::error::AppError;
use crate::use_cases::media::{MediaUpdateFormData, upload_media, delete_media, update_media};
use serde::Deserialize;

#[derive(Template)]
#[template(path = "pages/admin/media/index.html.j2")]
pub struct MediaIndexTemplate {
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
    context: HandlerContext,
    Query(params): Query<MediaQuery>,
) -> Result<impl IntoResponse, AppError> {
    // Get channels for sidebar
    let all_channels = channels::list_channels(&context.state.pool, &context.user_id).await?;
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
    let assets = media_assets::list_media_assets(
        &context.state.pool,
        &context.user_id,
        Some(50),
        Some(0),
        Some(filters),
    ).await?;

    // Get reference counts for each asset
    let mut display_assets = Vec::new();
    for asset in assets {
        let ref_count = media_assets::get_media_asset_reference_count(&context.state.pool, &asset.id)
            .await
            .unwrap_or(0);
        display_assets.push(MediaAssetDisplay {
            asset,
            reference_count: ref_count,
        });
    }

    let template = MediaIndexTemplate {
        channels: channel_sidebars,
        new_channel_url: "/admin/channels/new".to_string(),
        manage_channels_url: "/admin/channels/manage".to_string(),
        media_assets: display_assets,
        current_filter: params.mime_type,
    };

    let body = template
        .render()
        .map_err(|e| AppError::internal(&format!("Failed to render media index template: {}", e)))?;
    
    Ok(Html(body))
}

/// Upload new media asset
pub async fn media_upload(
    context: HandlerContext,
    mut multipart: Multipart,
) -> Result<impl IntoResponse, AppError> {
    let mut file_data: Option<(String, Vec<u8>)> = None;

    // Parse multipart form
    while let Some(field) = multipart.next_field().await.ok().flatten() {
        let field_name = field.name().unwrap_or("").to_string();
        
        if field_name == "file" {
            let file_name = field.file_name()
                .unwrap_or("upload")
                .to_string();
            
            let data = field.bytes().await
                .map_err(|e| AppError::validation(&format!("Failed to read file data: {}", e)))?
                .to_vec();

            file_data = Some((file_name, data));
            break;
        }
    }

    let (file_name, file_data) = file_data
        .ok_or_else(|| AppError::validation("No file provided"))?;

    // Delegate to use case
    upload_media(context, file_name, file_data).await?;
    
    Ok(Redirect::to("/admin/media"))
}

/// Delete media asset
pub async fn media_delete(
    context: HandlerContext,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    // Delegate to use case
    delete_media(context, id).await?;

    Ok(Redirect::to("/admin/media"))
}

/// Update media asset (tags)
pub async fn media_update(
    context: HandlerContext,
    Path(id): Path<String>,
    form: axum::extract::Form<MediaUpdateForm>,
) -> Result<impl IntoResponse, AppError> {
    let form_data = MediaUpdateFormData {
        tags: form.tags.clone(),
    };
    
    // Delegate to use case
    update_media(context, id, form_data).await?;

    Ok(Redirect::to("/admin/media"))
}

#[derive(Deserialize)]
pub struct MediaUpdateForm {
    tags: String,
}

/// Get media assets as JSON (for API/JS consumption)
pub async fn media_list_json(
    context: HandlerContext,
    Query(params): Query<MediaQuery>,
) -> Result<impl IntoResponse, AppError> {
    let filters = media_assets::MediaAssetFilters {
        mime_type: params.mime_type.clone(),
        tag: params.tag.clone(),
        ..Default::default()
    };

    let assets = media_assets::list_media_assets(
        &context.state.pool,
        &context.user_id,
        Some(50),
        Some(0),
        Some(filters),
    ).await?;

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
    
    Ok(Json(display_assets))
}

