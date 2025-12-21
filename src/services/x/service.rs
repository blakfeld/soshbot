use crate::services::x::XClient;
use crate::services::x::types as x_types;
use crate::store::channels;
use crate::types::Post;
use crate::db::AppPool;
use sqlx::SqlitePool;
use tracing::info;
use anyhow::Error;

/// Split text into chunks suitable for X thread
/// Each chunk should be <= 280 characters, but we reserve space for thread indicators
#[cfg_attr(test, allow(dead_code))]
pub(crate) fn split_into_thread_chunks(text: &str) -> Vec<String> {
    const MAX_CHUNK_LEN: usize = 270; // Reserve 10 chars for "1/5 " indicator
    let mut chunks = Vec::new();
    let mut current_chunk = String::new();
    
    // Split by sentences first, then by words if needed
    let sentences: Vec<&str> = text.split_inclusive(&['.', '!', '?', '\n']).collect();
    
    for sentence in sentences {
        // If adding this sentence would exceed limit, start new chunk
        if !current_chunk.is_empty() && current_chunk.len() + sentence.len() > MAX_CHUNK_LEN {
            chunks.push(current_chunk.trim().to_string());
            current_chunk = String::new();
        }
        
        current_chunk.push_str(sentence);
        
        // If single sentence is too long, split by words
        if current_chunk.len() > MAX_CHUNK_LEN {
            let words: Vec<String> = current_chunk.split_whitespace()
                .map(|s| s.to_string())
                .collect();
            current_chunk.clear();
            
            for word in words {
                if !current_chunk.is_empty() && current_chunk.len() + word.len() + 1 > MAX_CHUNK_LEN {
                    chunks.push(current_chunk.trim().to_string());
                    current_chunk = String::new();
                }
                
                if !current_chunk.is_empty() {
                    current_chunk.push(' ');
                }
                current_chunk.push_str(&word);
            }
        }
    }
    
    // Add remaining chunk
    if !current_chunk.trim().is_empty() {
        chunks.push(current_chunk.trim().to_string());
    }
    
    // Ensure no chunk exceeds limit
    chunks.iter_mut().for_each(|chunk| {
        if chunk.len() > MAX_CHUNK_LEN {
            *chunk = chunk[..MAX_CHUNK_LEN].to_string();
        }
    });
    
    chunks
}

/// X (Twitter) service for publishing posts to X
pub struct XService {
    pool: AppPool,
}

impl XService {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool: AppPool::from_sqlite(pool) }
    }

    /// Publish a post to X (Twitter)
    /// 
    /// # Arguments
    /// * `post` - The post to publish
    /// * `channel_id` - The ID of the X channel to publish to
    /// * `user_id` - The user ID that owns the channel (for authorization)
    /// * `channel_data` - Optional channel-specific data (e.g., tags, hashtags)
    /// 
    /// # Returns
    /// Returns the X tweet ID if successful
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

        let client = XClient::new(access_token);

        // Build text with channel-specific tags if provided
        // X has a 280 character limit
        let mut text = post.caption.clone();
        if let Some(data) = channel_data {
            if let Some(x_tags) = data.get("tags").and_then(|v| v.as_str()) {
                text.push_str("\n\n");
                text.push_str(x_tags);
            }
        }

        // Check if thread support is enabled in channel_data
        let enable_threads = channel_data
            .and_then(|d| d.get("enable_threads"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        // Split text into thread chunks if needed
        let text_chunks = if enable_threads && text.len() > 280 {
            split_into_thread_chunks(&text)
        } else {
            // Enforce 280 character limit for single tweet
            if text.len() > 280 {
                let mut truncated = text;
                truncated.truncate(277);
                truncated.push_str("...");
                info!("Truncated X post text to 280 characters");
                vec![truncated]
            } else {
                vec![text]
            }
        };

        // Handle media upload if available (only for first tweet in thread)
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
                
                // Determine media type from URL or content
                let media_type = if post.media_type == "video" {
                    "video/mp4" // Twitter supports various video formats
                } else {
                    "image/jpeg" // Default to JPEG for images
                };
                
                // Upload media to Twitter
                let media_id = client.upload_media(&media_data, media_type).await
                    .map_err(|e| anyhow::anyhow!("Failed to upload media to X: {:?}", e))?;
                
                media_ids.push(media_id);
                info!("Uploaded media to X, media_id: {}", media_ids[0]);
            }
        }

        // Create thread of tweets
        let mut previous_tweet_id: Option<String> = None;
        let mut tweet_ids = Vec::new();
        
        for (index, chunk) in text_chunks.iter().enumerate() {
            let is_first = index == 0;
            let is_last = index == text_chunks.len() - 1;
            
            // Add thread indicator (e.g., "1/3") if multiple tweets
            let mut tweet_text = chunk.clone();
            if text_chunks.len() > 1 {
                let indicator = format!("{}/{} ", index + 1, text_chunks.len());
                tweet_text = format!("{}{}", indicator, tweet_text);
                
                // Ensure we don't exceed limit with indicator
                if tweet_text.len() > 280 {
                    let max_text_len = 280 - indicator.len();
                    tweet_text = format!("{}{}", indicator, &chunk[..max_text_len.min(chunk.len())]);
                }
            }
            
            // Create tweet with optional media (only on first tweet) and reply_to (for subsequent tweets)
            let create_req = x_types::CreateTweetRequest {
                text: tweet_text,
                media: if is_first && !media_ids.is_empty() {
                    Some(x_types::CreateTweetMedia { media_ids: media_ids.clone() })
                } else {
                    None
                },
                reply_to: previous_tweet_id.clone(),
            };

            let response = client.create_tweet(&create_req).await
                .map_err(|e| anyhow::anyhow!("Failed to create X tweet {}: {:?}", index + 1, e))?;

            let tweet_id = response.data.id.clone();
            tweet_ids.push(tweet_id.clone());
            previous_tweet_id = Some(tweet_id);
            
            info!("Published tweet {}/{} for post {} to X channel {}: {}", 
                  index + 1, text_chunks.len(), post.id, channel_id, response.data.id);
            
            // Small delay between tweets to avoid rate limits
            if !is_last {
                tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
            }
        }

        // Return the first tweet ID (main tweet in thread)
        let main_tweet_id = tweet_ids.first()
            .ok_or_else(|| anyhow::anyhow!("No tweets created"))?
            .clone();
        
        info!("Published thread ({} tweets) for post {} to X channel {}: {}", 
              tweet_ids.len(), post.id, channel_id, main_tweet_id);
        
        Ok(main_tweet_id)
    }
}

