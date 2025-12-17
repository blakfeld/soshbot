use crate::types::MediaAsset;
use crate::http::context::HandlerContext;
use crate::http::error::AppError;
use crate::store::media_assets;
use crate::services::media_processing::{
    process_image, get_mime_type_from_filename, is_image, 
    validate_file_size, validate_file_type, calculate_file_hash
};
use crate::services::file_storage::extract_storage_path;
use crate::utils::timestamp;
use tracing::{info, warn};

/// Form data for updating media asset tags
pub struct MediaUpdateFormData {
    pub tags: String,
}

/// Result of uploading a media asset
pub struct UploadMediaResult {
    pub asset_id: String,
}

/// Result of updating a media asset
pub struct UpdateMediaResult {
    pub asset_id: String,
}

/// Upload a new media asset
pub async fn upload_media(
    context: HandlerContext,
    file_name: String,
    file_data: Vec<u8>,
) -> Result<UploadMediaResult, AppError> {
    // Validate file size
    validate_file_size(file_data.len() as u64)
        .map_err(|e| AppError::validation(&format!("{}", e)))?;

    // Get MIME type
    let mime_type = get_mime_type_from_filename(&file_name);
    
    // Validate file type
    validate_file_type(&mime_type)
        .map_err(|e| AppError::validation(&format!("{}", e)))?;

    // Calculate file hash for duplicate detection
    let file_hash = calculate_file_hash(&file_data);
    
    // Check for duplicate
    if let Ok(Some(existing_asset)) = media_assets::get_media_by_hash(&context.state.pool, &file_hash, &context.user_id).await {
        // Duplicate found - return existing asset info
        info!("Duplicate file detected, reusing existing media asset: {}", existing_asset.id);
        return Ok(UploadMediaResult { asset_id: existing_asset.id });
    }

    // Generate unique filename
    let timestamp_nanos = timestamp::now_nanos();
    let stored_filename = format!("{}_{}", timestamp_nanos, file_name);
    
    // Upload file to storage
    let storage_path = format!("uploads/{}", stored_filename);
    let stored_path = context.state.storage.upload(&storage_path, &file_data, &mime_type).await?;

    let now = timestamp::now();

    // Process image to get dimensions and generate thumbnail
    let (width, height, thumbnail_path) = if is_image(&mime_type) {
        match process_image(&stored_path, context.state.storage.clone()).await {
            Ok((w, h, thumb)) => (Some(w), Some(h), thumb),
            Err(e) => {
                warn!("Failed to process image: {}", e);
                (None, None, None)
            }
        }
    } else {
        (None, None, None)
    };

    // Create media asset record
    let asset_id = format!("media_{}", timestamp_nanos);
    let file_url = context.state.storage.get_url(&stored_path);
    let asset = MediaAsset {
        id: asset_id.clone(),
        user_id: context.user_id.clone(),
        filename: file_name.clone(),
        stored_filename: stored_filename.clone(),
        file_path: file_url,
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

    if let Err(e) = media_assets::create_media_asset(&context.state.pool, asset).await {
        // Clean up file from storage on error
        let _ = context.state.storage.delete(&stored_path).await;
        return Err(e.into());
    }
    
    info!("Created media asset: {}", asset_id);
    Ok(UploadMediaResult { asset_id })
}

/// Delete a media asset
pub async fn delete_media(
    context: HandlerContext,
    asset_id: String,
) -> Result<(), AppError> {
    // Verify ownership
    media_assets::get_media_asset(&context.state.pool, &asset_id, &context.user_id).await?
        .ok_or_else(|| AppError::not_found("Media asset"))?;

    // Check reference count
    let ref_count = media_assets::get_media_asset_reference_count(&context.state.pool, &asset_id)
        .await
        .unwrap_or(0);
    
    if ref_count > 0 {
        return Err(AppError::validation(&format!(
            "Cannot delete media asset: it is used by {} post(s)",
            ref_count
        )));
    }

    // Soft delete
    media_assets::delete_media_asset(&context.state.pool, &asset_id, &context.user_id).await?;

    // Optionally delete file (for now, we'll keep it for safety)
    // TODO: Add cleanup job for orphaned files

    Ok(())
}

/// Update a media asset (tags)
pub async fn update_media(
    context: HandlerContext,
    asset_id: String,
    form: MediaUpdateFormData,
) -> Result<UpdateMediaResult, AppError> {
    // Verify ownership
    media_assets::get_media_asset(&context.state.pool, &asset_id, &context.user_id).await?
        .ok_or_else(|| AppError::not_found("Media asset"))?;

    // Parse tags
    let tags: Vec<String> = form.tags
        .split(',')
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect();

    media_assets::update_media_asset(&context.state.pool, &asset_id, &context.user_id, Some(tags), None).await?;

    Ok(UpdateMediaResult { asset_id })
}

/// Find or create a media asset from a storage URL
/// This is used when a post references a media file that may or may not already be a media asset.
/// Returns the media asset ID if one was found or created, None otherwise.
/// 
/// The hash calculation is done in a blocking task to avoid blocking the async runtime.
pub async fn find_or_create_media_asset_from_url(
    context: &HandlerContext,
    media_url: &str,
) -> Result<Option<String>, AppError> {
    // Extract storage path from URL
    let storage_path = extract_storage_path(media_url);
    
    // Check if media asset already exists by storage path
    let stored_filename = storage_path.split('/').next_back().unwrap_or(&storage_path);
        match media_assets::get_media_by_filename(&context.state.pool, stored_filename, &context.user_id).await {
        Ok(Some(existing_asset)) => {
            return Ok(Some(existing_asset.id));
        }
        Ok(None) => {
            // Download file from storage to calculate hash and process
            let file_data_opt = match context.state.storage.download(&storage_path).await {
                Ok(data) if !data.is_empty() => Some(data),
                _ => {
                    warn!("Failed to read file from storage or file is empty");
                    return Ok(None);
                }
            };
            
            if let Some(file_data) = file_data_opt {
                // Calculate hash in a blocking task to avoid blocking the async runtime
                let file_data_clone = file_data.clone();
                let file_hash = tokio::task::spawn_blocking(move || {
                    calculate_file_hash(&file_data_clone)
                }).await.map_err(|e| AppError::internal(&format!("Failed to calculate file hash: {}", e)))?;
            
                // Check for duplicate by hash
                match media_assets::get_media_by_hash(&context.state.pool, &file_hash, &context.user_id).await {
                    Ok(Some(existing_asset)) => {
                        // Duplicate found - reuse existing
                        return Ok(Some(existing_asset.id));
                    }
                    Ok(None) => {
                        // New file - create asset
                        let mime_type = get_mime_type_from_filename(stored_filename);
                        let file_size = file_data.len() as u64;
                        
                        let (width, height, thumbnail_path) = if is_image(&mime_type) {
                            match process_image(&storage_path, context.state.storage.clone()).await {
                                Ok((w, h, thumb)) => (Some(w), Some(h), thumb),
                                Err(e) => {
                                    warn!("Failed to process image: {}", e);
                                    (None, None, None)
                                }
                            }
                        } else {
                            (None, None, None)
                        };
                        
                        let now = timestamp::now();
                        let asset_id = format!("media_{}", now);
                        let asset = MediaAsset {
                            id: asset_id.clone(),
                            user_id: context.user_id.clone(),
                            filename: stored_filename.to_string(),
                            stored_filename: stored_filename.to_string(),
                            file_path: media_url.to_string(),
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
                        
                        match media_assets::create_media_asset(&context.state.pool, asset).await {
                            Ok(_) => Ok(Some(asset_id)),
                            Err(e) => {
                                warn!("Failed to create media asset: {}", e);
                                Ok(None)
                            }
                        }
                    }
                    Err(e) => {
                        warn!("Failed to check for duplicate media asset by hash: {}", e);
                        Ok(None)
                    }
                }
            } else {
                Ok(None)
            }
        }
        Err(e) => {
            warn!("Failed to check for existing media asset by filename: {}", e);
            Ok(None)
        }
    }
}

