use crate::services::bluesky::BlueskyClient;
use crate::store::channels;
use crate::types::Post;
use crate::db::AppPool;
use sqlx::SqlitePool;
use tracing::info;
use anyhow::Error;
use unicode_segmentation::UnicodeSegmentation;

/// Bluesky service for publishing posts to Bluesky
pub struct BlueskyService {
    pool: AppPool,
}

impl BlueskyService {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool: AppPool::from_sqlite(pool) }
    }

    /// Publish a post to Bluesky
    /// 
    /// # Arguments
    /// * `post` - The post to publish
    /// * `channel_id` - The ID of the Bluesky channel to publish to
    /// * `user_id` - The user ID that owns the channel (for authorization)
    /// * `channel_data` - Optional channel-specific data
    /// 
    /// # Returns
    /// Returns the Bluesky post URI if successful
    pub async fn publish_post(
        &self,
        post: &Post,
        channel_id: &str,
        user_id: &str,
        channel_data: Option<&serde_json::Value>,
    ) -> Result<String, Error> {
        // Get channel config (access_jwt, did)
        // For Bluesky, we store access_jwt in access_token and did in user_id field
        let (access_jwt, did) = channels::get_channel_config(&self.pool, channel_id, user_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("Channel config not found for channel: {}", channel_id))?;

        let client = BlueskyClient::new(access_jwt, did);

        // Build text with channel-specific tags if provided
        // Bluesky has a 300 grapheme limit
        let mut text = post.caption.clone();
        if let Some(data) = channel_data {
            if let Some(bluesky_tags) = data.get("tags").and_then(|v| v.as_str()) {
                text.push_str("\n\n");
                text.push_str(bluesky_tags);
            }
        }

        // Enforce 300 grapheme limit
        let grapheme_count = BlueskyClient::count_graphemes(&text);
        if grapheme_count > 300 {
            // Truncate to 297 graphemes and add "..."
            let mut truncated = String::new();
            for (count, grapheme) in text.graphemes(true).enumerate() {
                if count + 3 >= 300 {
                    break;
                }
                truncated.push_str(grapheme);
            }
            truncated.push_str("...");
            text = truncated;
            info!("Truncated Bluesky post text to 300 graphemes");
        }

        // Handle media upload if available
        let mut embed = None;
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
                
                // Upload blob to Bluesky
                let blob_ref = client.upload_blob(&media_data, mime_type).await
                    .map_err(|e| anyhow::anyhow!("Failed to upload blob to Bluesky: {:?}", e))?;
                
                // Create embed (Bluesky supports up to 4 images)
                embed = Some(crate::services::bluesky::types::PostEmbed {
                    type_field: "app.bsky.embed.images".to_string(),
                    images: vec![
                        crate::services::bluesky::types::EmbedImage {
                            image: blob_ref,
                            alt: post.caption.clone(),
                        }
                    ],
                });
                
                info!("Uploaded media to Bluesky");
            }
        }

        // Create Bluesky post
        let response = client.create_post(&text, embed).await
            .map_err(|e| anyhow::anyhow!("Failed to create Bluesky post: {:?}", e))?;

        let post_uri = response.uri;
        info!("Published post {} to Bluesky channel {}: {}", post.id, channel_id, post_uri);
        
        Ok(post_uri)
    }
}

