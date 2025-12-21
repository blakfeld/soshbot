use crate::services::threads::ThreadsClient;
use crate::services::threads::types as threads_types;
use crate::store::channels;
use crate::types::Post;
use crate::db::AppPool;
use sqlx::SqlitePool;
use tracing::info;
use anyhow::Error;

/// Threads service for publishing posts to Threads
pub struct ThreadsService {
    pool: AppPool,
}

impl ThreadsService {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool: AppPool::from_sqlite(pool) }
    }

    /// Publish a post to Threads
    /// 
    /// # Arguments
    /// * `post` - The post to publish
    /// * `channel_id` - The ID of the Threads channel to publish to
    /// * `user_id` - The user ID that owns the channel (for authorization)
    /// * `channel_data` - Optional channel-specific data (e.g., tags)
    /// 
    /// # Returns
    /// Returns the Threads post ID if successful
    pub async fn publish_post(
        &self,
        post: &Post,
        channel_id: &str,
        user_id: &str,
        channel_data: Option<&serde_json::Value>,
    ) -> Result<String, Error> {
        // Get channel config (access_token, threads_user_id)
        let (access_token, threads_user_id) = channels::get_channel_config(&self.pool, channel_id, user_id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("Channel config not found for channel: {}", channel_id))?;

        let client = ThreadsClient::new(access_token, threads_user_id);

        // Build text with channel-specific tags if provided
        // Threads has a 500 character limit
        let mut text = post.caption.clone();
        if let Some(data) = channel_data {
            if let Some(threads_tags) = data.get("tags").and_then(|v| v.as_str()) {
                text.push_str("\n\n");
                text.push_str(threads_tags);
            }
        }

        // Enforce 500 character limit
        if text.len() > 500 {
            text.truncate(497);
            text.push_str("...");
            info!("Truncated Threads post text to 500 characters");
        }

        // Prepare media URLs if available
        let media_urls = if let Some(media_url) = &post.media_url {
            Some(vec![media_url.clone()])
        } else {
            None
        };

        // Create Threads post
        let create_req = threads_types::CreateThreadRequest {
            text: Some(text),
            media_urls,
        };

        let response = client.create_thread(&create_req).await
            .map_err(|e| anyhow::anyhow!("Failed to create Threads post: {:?}", e))?;

        let thread_id = response.id;
        info!("Published post {} to Threads channel {}: {}", post.id, channel_id, thread_id);
        
        Ok(thread_id)
    }
}

