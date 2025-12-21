use crate::services::facebook::FacebookClient;
use crate::services::facebook::types as facebook_types;
use crate::store::channels;
use crate::types::Post;
use crate::db::AppPool;
use sqlx::SqlitePool;
use tracing::info;
use anyhow::Error;

/// Facebook service for publishing posts to Facebook Pages
pub struct FacebookService {
    pool: AppPool,
}

impl FacebookService {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool: AppPool::from_sqlite(pool) }
    }

    /// Publish a post to a Facebook Page
    /// 
    /// # Arguments
    /// * `post` - The post to publish
    /// * `channel_id` - The ID of the Facebook channel to publish to
    /// * `user_id` - The user ID that owns the channel (for authorization)
    /// * `channel_data` - Optional channel-specific data (e.g., tags)
    /// 
    /// # Returns
    /// Returns the Facebook post ID if successful
    pub async fn publish_post(
        &self,
        post: &Post,
        channel_id: &str,
        user_id: &str,
        channel_data: Option<&serde_json::Value>,
    ) -> Result<String, Error> {
        // Get channel config (page_access_token, page_id)
        // For Facebook, we store page_access_token in access_token and page_id in config_data
        let (access_token, _) = channels::get_channel_config(&self.pool, channel_id, user_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("Channel config not found for channel: {}", channel_id))?;

        // Get page_id from config_data
        let config_data = channels::get_channel_config_data(&self.pool, channel_id, user_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("Channel config_data not found for channel: {}", channel_id))?;
        
        let page_id = config_data
            .get("page_id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Page ID not found in channel config_data"))?;

        let client = FacebookClient::new(access_token, page_id.to_string());

        // Build message with channel-specific tags if provided
        let mut message = post.caption.clone();
        if let Some(data) = channel_data {
            if let Some(facebook_tags) = data.get("tags").and_then(|v| v.as_str()) {
                message.push_str("\n\n");
                message.push_str(facebook_tags);
            }
        }

        // Determine if we have media or just text
        if let Some(media_url) = &post.media_url {
            // Post with photo
            let create_req = facebook_types::CreatePhotoPostRequest {
                url: media_url.clone(),
                caption: Some(message),
                published: Some(true),
            };

            let response = client.create_photo_post(&create_req).await
                .map_err(|e| anyhow::anyhow!("Failed to create Facebook photo post: {:?}", e))?;

            let post_id = response.id;
            info!("Published post {} to Facebook channel {}: {}", post.id, channel_id, post_id);
            
            Ok(post_id)
        } else {
            // Text-only post
            let create_req = facebook_types::CreateFeedPostRequest {
                message,
                published: Some(true),
            };

            let response = client.create_feed_post(&create_req).await
                .map_err(|e| anyhow::anyhow!("Failed to create Facebook feed post: {:?}", e))?;

            let post_id = response.id;
            info!("Published post {} to Facebook channel {}: {}", post.id, channel_id, post_id);
            
            Ok(post_id)
        }
    }
}

