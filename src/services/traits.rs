use crate::types::Post;
use anyhow::Error;

/// Trait for channel services that can publish posts
/// Each platform (Instagram, Facebook, X, etc.) implements this trait
pub trait ChannelService: Send + Sync {
    /// Publish a post to the channel
    /// 
    /// # Arguments
    /// * `post` - The post to publish
    /// * `channel_id` - The ID of the channel to publish to
    /// * `user_id` - The user ID that owns the channel (for authorization)
    /// * `channel_data` - Optional channel-specific data (e.g., tags, hashtags)
    /// 
    /// # Returns
    /// Returns the platform-specific post ID (e.g., Instagram media ID, X tweet ID) if successful
    fn publish_post(
        &self,
        post: &Post,
        channel_id: &str,
        user_id: &str,
        channel_data: Option<&serde_json::Value>,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<String, Error>> + Send + '_>>;

    /// Validate that the channel credentials are still valid
    /// 
    /// # Arguments
    /// * `channel_id` - The ID of the channel to validate
    /// * `user_id` - The user ID that owns the channel
    /// 
    /// # Returns
    /// Ok(()) if credentials are valid, Error if invalid or expired
    fn validate_credentials(
        &self,
        channel_id: &str,
        user_id: &str,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), Error>> + Send + '_>>;

    /// Get the character limit for this channel type
    /// Returns None if there's no limit
    fn character_limit(&self) -> Option<usize>;
}

