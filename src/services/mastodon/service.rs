use crate::services::mastodon::MastodonClient;
use crate::services::mastodon::types as mastodon_types;
use crate::store::channels;
use crate::types::Post;
use crate::db::AppPool;
use sqlx::SqlitePool;
use tracing::info;
use anyhow::Error;

/// Mastodon service for publishing posts to Mastodon instances
pub struct MastodonService {
    pool: AppPool,
}

impl MastodonService {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool: AppPool::from_sqlite(pool) }
    }

    /// Publish a post to Mastodon
    /// 
    /// # Arguments
    /// * `post` - The post to publish
    /// * `channel_id` - The ID of the Mastodon channel to publish to
    /// * `user_id` - The user ID that owns the channel (for authorization)
    /// * `channel_data` - Optional channel-specific data (e.g., visibility, content warning)
    /// 
    /// # Returns
    /// Returns the Mastodon status ID if successful
    pub async fn publish_post(
        &self,
        post: &Post,
        channel_id: &str,
        user_id: &str,
        channel_data: Option<&serde_json::Value>,
    ) -> Result<String, Error> {
        // Get channel config (access_token)
        let (access_token, _) = channels::get_channel_config(&self.pool, channel_id, user_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("Channel config not found for channel: {}", channel_id))?;

        // Get instance_url from config_data
        let config_data = channels::get_channel_config_data(&self.pool, channel_id, user_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("Channel config_data not found for channel: {}", channel_id))?;
        
        let instance_url = config_data
            .get("instance_url")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Instance URL not found in channel config_data"))?;

        let client = MastodonClient::new(instance_url.to_string(), access_token);

        // Get instance info to check character limits
        let instance_info = client.get_instance_info().await
            .map_err(|e| anyhow::anyhow!("Failed to get Mastodon instance info: {:?}", e))?;
        
        let max_chars = instance_info.max_toot_chars.unwrap_or(500); // Default 500 if not specified

        // Build status text with channel-specific tags if provided
        let mut status = post.caption.clone();
        if let Some(data) = channel_data {
            if let Some(mastodon_tags) = data.get("tags").and_then(|v| v.as_str()) {
                status.push_str("\n\n");
                status.push_str(mastodon_tags);
            }
        }

        // Enforce character limit
        if status.len() > max_chars as usize {
            status.truncate((max_chars as usize).saturating_sub(3));
            status.push_str("...");
            info!("Truncated Mastodon post text to {} characters", max_chars);
        }

        // Extract visibility and content warning from channel_data
        let visibility = channel_data
            .and_then(|d| d.get("visibility"))
            .and_then(|v| v.as_str())
            .unwrap_or("public")
            .to_string();
        
        let spoiler_text = channel_data
            .and_then(|d| d.get("spoiler_text"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        // Handle media upload if available
        let mut media_ids = Vec::new();
        if let Some(media_url) = &post.media_url {
            // Download media from URL
            let media_response = reqwest::Client::new()
                .get(media_url)
                .send()
                .await
                .map_err(|e| anyhow::anyhow!("Failed to download media: {}", e))?;
            
            if media_response.status().is_success() {
                let media_data = media_response.bytes().await
                    .map_err(|e| anyhow::anyhow!("Failed to read media data: {}", e))?;
                
                // Determine media type
                let mime_type = if post.media_type == "video" {
                    "video/mp4"
                } else {
                    "image/jpeg" // Default to JPEG
                };
                
                // Upload media to Mastodon
                let media_id = client.upload_media(&media_data, mime_type, Some(&post.caption)).await
                    .map_err(|e| anyhow::anyhow!("Failed to upload media to Mastodon: {:?}", e))?;
                
                media_ids.push(media_id);
                info!("Uploaded media to Mastodon, media_id: {}", media_ids[0]);
            }
        }

        // Create Mastodon status
        let create_req = mastodon_types::CreateStatusRequest {
            status,
            media_ids: if media_ids.is_empty() { None } else { Some(media_ids) },
            spoiler_text,
            visibility: Some(visibility),
        };

        let response = client.create_status(&create_req).await
            .map_err(|e| anyhow::anyhow!("Failed to create Mastodon status: {:?}", e))?;

        let status_id = response.id;
        info!("Published post {} to Mastodon channel {}: {}", post.id, channel_id, status_id);
        
        Ok(status_id)
    }
}

