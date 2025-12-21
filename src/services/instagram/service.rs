use crate::services::instagram::InstagramClient;
use crate::services::instagram::types as instagram_types;
use crate::store::channels;
use crate::types::Post;
use crate::db::AppPool;
use sqlx::SqlitePool;
use tracing::info;
use anyhow::Error;

/// Instagram service for publishing posts to Instagram channels
pub struct InstagramService {
    pool: AppPool,
}

impl InstagramService {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool: AppPool::from_sqlite(pool) }
    }

    /// Publish a post to an Instagram channel
    /// 
    /// # Arguments
    /// * `post` - The post to publish
    /// * `channel_id` - The ID of the Instagram channel to publish to
    /// * `user_id` - The user ID that owns the channel (for authorization)
    /// * `channel_data` - Optional channel-specific data (e.g., tags)
    /// 
    /// # Returns
    /// Returns the Instagram media ID if successful
    pub async fn publish_post(
        &self,
        post: &Post,
        channel_id: &str,
        user_id: &str,
        channel_data: Option<&serde_json::Value>,
    ) -> Result<String, Error> {
        // Get channel config (access token, user_ig_id)
        let (access_token, user_ig_id) = channels::get_channel_config(&self.pool, channel_id, user_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("Channel config not found for channel: {}", channel_id))?;

        let client = InstagramClient::new(access_token, user_ig_id);

        // Build caption with channel-specific tags if provided
        let mut caption = post.caption.clone();
        if let Some(data) = channel_data {
            if let Some(instagram_tags) = data.get("tags").and_then(|v| v.as_str()) {
                caption.push_str("\n\n");
                caption.push_str(instagram_tags);
            }
        }

        // Determine media type and create appropriate request
        let media_url = post.media_url.as_ref()
            .ok_or_else(|| anyhow::anyhow!("Post has no media URL"))?;

        // For now, handle image posts
        // TODO: Handle video posts and carousels
        let create_req = if post.media_type == "video" {
            instagram_types::CreateContainerRequest::Reels {
                media_url: instagram_types::MediaUrl::Video(media_url.clone()),
                caption: Some(caption),
                cover_url: None,
                share_to_feed: true,
            }
        } else {
            instagram_types::CreateContainerRequest::Image {
                alt_text: None,
                collaborators: Vec::new(),
                cover_url: None,
                caption: Some(caption),
                media_url: instagram_types::MediaUrl::Image(media_url.clone()),
                resumeable: false,
                is_carousel_item: false,
            }
        };

        // Create container
        let container_resp = client.create_container(&create_req).await
            .map_err(|e| anyhow::anyhow!("Failed to create Instagram container: {:?}", e))?;

        let container_id = container_resp.container_id;

        // Wait for container to be ready (poll status)
        // Instagram requires checking container status before publishing
        let mut attempts = 0;
        let max_attempts = 30; // 30 attempts with 2 second delay = 60 seconds max wait
        
        loop {
            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
            attempts += 1;

            let status_req = instagram_types::GetContainerStatusRequest {
                container_id: container_id.clone(),
                fields: vec!["id".to_string(), "status_code".to_string()],
            };

            match client.get_container_status(status_req).await {
                Ok(status_resp) => {
                    match status_resp.status_code {
                        instagram_types::InstagramStatusCode::Finished | instagram_types::InstagramStatusCode::Published => {
                            break;
                        }
                        instagram_types::InstagramStatusCode::Error | instagram_types::InstagramStatusCode::Expired => {
                            return Err(anyhow::anyhow!("Container status error: {:?}", status_resp.status_code));
                        }
                        instagram_types::InstagramStatusCode::InProgress => {
                            if attempts >= max_attempts {
                                return Err(anyhow::anyhow!("Container processing timeout"));
                            }
                            continue;
                        }
                    }
                }
                Err(e) => {
                    if attempts >= max_attempts {
                        return Err(anyhow::anyhow!("Failed to check container status: {:?}", e));
                    }
                    continue;
                }
            }
        }

        // Publish the container
        let publish_req = instagram_types::PublishRequest {
            container_id,
        };

        let publish_resp = client.publish(publish_req).await
            .map_err(|e| anyhow::anyhow!("Failed to publish to Instagram: {:?}", e))?;

        let ig_media_id = publish_resp.id.clone();
        info!("Published post {} to Instagram channel {}: {}", post.id, channel_id, ig_media_id);
        
        Ok(ig_media_id)
    }
}

