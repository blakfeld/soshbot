use crate::store::{posts, published_posts};
use crate::types::{Post, Channel, ChannelType};
use crate::services::instagram::InstagramService;
use crate::db::AppPool;
use crate::utils::timestamp;
use tracing::{info, warn, error};

/// Determine if an error is transient (retryable) or permanent
fn is_transient_error(error: &anyhow::Error) -> bool {
    let error_str = format!("{:?}", error).to_lowercase();
    
    // Transient errors (retryable):
    // - Network errors
    // - Rate limiting
    // - Timeout errors
    // - Internal server errors (5xx)
    // - Service unavailable
    
    if error_str.contains("network") || 
       error_str.contains("timeout") || 
       error_str.contains("connection") ||
       error_str.contains("rate limit") ||
       error_str.contains("too many requests") ||
       error_str.contains("internal server error") ||
       error_str.contains("service unavailable") ||
       error_str.contains("502") ||
       error_str.contains("503") ||
       error_str.contains("504") {
        return true;
    }
    
    // Permanent errors (not retryable):
    // - Unauthorized (401) - invalid token
    // - Forbidden (403) - permission denied
    // - Not Found (404) - resource doesn't exist
    // - Bad Request (400) - invalid request format
    // - Media errors
    
    if error_str.contains("unauthorized") ||
       error_str.contains("forbidden") ||
       error_str.contains("not found") ||
       error_str.contains("bad request") ||
       error_str.contains("invalid") ||
       error_str.contains("media") ||
       error_str.contains("401") ||
       error_str.contains("403") ||
       error_str.contains("404") ||
       error_str.contains("400") {
        return false;
    }
    
    // Default to retryable for unknown errors (conservative approach)
    true
}

/// Calculate next retry time using exponential backoff
/// Returns delays: 1min, 5min, 15min, 1hour
fn calculate_next_retry_time(retry_count: i64) -> u64 {
    let delays = [60, 300, 900, 3600]; // 1min, 5min, 15min, 1hour in seconds
    let delay_index = (retry_count as usize).min(delays.len() - 1);
    let delay = delays[delay_index];
    
    timestamp::now() + delay
}

/// Get posts that are due to be published (schedule_time <= now)
pub async fn get_due_posts(pool: &AppPool) -> Result<Vec<(Post, Vec<Channel>, u64)>, anyhow::Error> {
    let now = timestamp::now();
    
    let now_i64 = now as i64;
    let rows = sqlx::query!(
        r#"
        SELECT 
            p.id, p.user_id, p.media_url, p.caption, p.tags, p.location, p.media_type, p.status, p.created_at, p.updated_at,
            sp.schedule_time,
            c.id as channel_id, c.user_id as channel_user_id, c.name as channel_name, c.channel_type, c.created_at as channel_created_at, c.updated_at as channel_updated_at
        FROM scheduled_posts sp
        INNER JOIN posts p ON sp.post_id = p.id
        INNER JOIN post_channels pc ON p.id = pc.post_id
        INNER JOIN channels c ON pc.channel_id = c.id
        WHERE sp.schedule_time <= ?
        ORDER BY sp.schedule_time ASC
        "#,
        now_i64
    )
    .fetch_all(pool.inner())
    .await?;

    // Group by post_id
    use std::collections::HashMap;
    let mut posts_map: HashMap<String, (Post, Vec<Channel>, u64)> = HashMap::new();

    for row in rows {
        let post_id = row.id.as_ref().cloned().unwrap_or_default();
        let schedule_time = row.schedule_time as u64;
        
        if !posts_map.contains_key(&post_id) {
            let tags: Vec<String> = serde_json::from_str(&row.tags).unwrap_or_default();
            let status = crate::types::PostStatus::parse(&row.status);
            let post = Post {
                id: row.id.as_ref().cloned().unwrap_or_default(),
                user_id: row.user_id,
                media_url: row.media_url,
                caption: row.caption,
                tags,
                location: row.location,
                media_type: row.media_type,
                status,
                created_at: row.created_at as u64,
                updated_at: row.updated_at as u64,
            };
            posts_map.insert(post_id.clone(), (post, Vec::new(), schedule_time));
        }

        if let Some(channel_id) = &row.channel_id {
            let channel_type = match row.channel_type.as_str() {
                "Instagram" => ChannelType::Instagram,
                _ => ChannelType::Instagram, // Default
            };
            let channel = Channel {
                id: channel_id.clone(),
                user_id: row.channel_user_id.clone(),
                name: row.channel_name.clone(),
                channel_type,
                created_at: row.channel_created_at as u64,
                updated_at: row.channel_updated_at as u64,
            };
            if let Some((_, channels, _)) = posts_map.get_mut(&post_id) {
                if !channels.iter().any(|c| c.id == channel.id) {
                    channels.push(channel);
                }
            }
        }
    }

    let mut result: Vec<(Post, Vec<Channel>, u64)> = posts_map.into_values().collect();
    // Sort by schedule_time ASC (earliest first)
    result.sort_by_key(|(_, _, schedule_time)| *schedule_time);
    Ok(result)
}

/// Publish a post to a specific channel
async fn publish_to_channel(
    pool: &AppPool,
    post: &Post,
    channel: &Channel,
    channel_data: Option<&serde_json::Value>,
) -> Result<(), anyhow::Error> {
    match channel.channel_type {
        ChannelType::Instagram => {
            let instagram_service = InstagramService::new(pool.as_sqlite().clone());
            let ig_media_id = instagram_service.publish_post(
                post,
                &channel.id,
                &post.user_id,
                channel_data,
            ).await?;
            
            // Record successful publish
            if let Err(e) = published_posts::record_published_post(
                pool,
                &post.id,
                &channel.id,
                &post.user_id,
                Some(&ig_media_id),
                "success",
                None,
            ).await {
                warn!(?e, "Failed to record published post in history");
            }
            
            Ok(())
        }
    }
}

/// Record a failed publish with retry information
async fn record_failed_publish_with_retry(
    pool: &AppPool,
    post_id: &str,
    channel_id: &str,
    user_id: &str,
    error_message: &str,
) -> Result<(), anyhow::Error> {
    // Find the most recent failed record for this post+channel
    let existing = sqlx::query!(
        r#"
        SELECT id, retry_count, max_retries
        FROM published_posts
        WHERE post_id = ? AND channel_id = ? AND status = 'failed'
        ORDER BY created_at DESC
        LIMIT 1
        "#,
        post_id, channel_id
    )
    .fetch_optional(pool.inner())
    .await?;
    
    let now = timestamp::now_i64();
    
    if let Some(existing_record) = existing {
        // Update existing record
        let retry_count = existing_record.retry_count.unwrap_or(0) + 1;
        let max_retries = existing_record.max_retries.unwrap_or(3);
        
        if retry_count < max_retries {
            let next_retry_at = calculate_next_retry_time(retry_count) as i64;
            published_posts::update_retry_info(
                pool,
                &existing_record.id.unwrap_or_default(),
                retry_count,
                Some(now as u64),
                Some(next_retry_at as u64),
            ).await?;
        } else {
            // Max retries reached, don't set next_retry_at
            published_posts::update_retry_info(
                pool,
                &existing_record.id.unwrap_or_default(),
                retry_count,
                Some(now as u64),
                None,
            ).await?;
        }
    } else {
        // Create new failed record with retry info
        let retry_count = 0;
        let next_retry_at = calculate_next_retry_time(retry_count) as i64;
        
        let published_post = published_posts::record_published_post(
            pool,
            post_id,
            channel_id,
            user_id,
            None,
            "failed",
            Some(error_message),
        ).await?;
        
        // Update with retry info
        published_posts::update_retry_info(
            pool,
            &published_post.id,
            retry_count,
            None,
            Some(next_retry_at as u64),
        ).await?;
    }
    
    Ok(())
}

/// Remove a post from scheduled_posts after publishing
async fn mark_post_as_published(pool: &AppPool, post_id: &str) -> Result<(), anyhow::Error> {
    sqlx::query!("DELETE FROM scheduled_posts WHERE post_id = ?", post_id)
        .execute(pool.inner())
        .await?;
    Ok(())
}

/// Retry failed posts that are ready for retry
pub async fn retry_failed_posts(pool: &AppPool) -> Result<(), anyhow::Error> {
    let failed_posts = published_posts::get_failed_posts_for_retry(pool).await?;
    
    if failed_posts.is_empty() {
        return Ok(());
    }
    
    info!("Found {} failed posts ready for retry", failed_posts.len());
    
    for failed_post in failed_posts {
        // Get the original post
        let post = match posts::get_post(pool, &failed_post.post_id, &failed_post.user_id).await? {
            Some(p) => p,
            None => {
                warn!("Post {} not found for retry, skipping", failed_post.post_id);
                continue;
            }
        };
        
        // Get the channel
        let channel = match crate::store::channels::get_channel(pool, &failed_post.channel_id, &failed_post.user_id).await? {
            Some(c) => c,
            None => {
                warn!("Channel {} not found for retry, skipping", failed_post.channel_id);
                continue;
            }
        };
        
        // Get channel-specific data
        let post_channels_data = posts::get_post_channels(pool, &post.id, &post.user_id).await?;
        let channel_data = post_channels_data.iter()
            .find(|pc| pc.channel_id == channel.id)
            .and_then(|pc| pc.channel_specific_data.as_ref());
        
        info!("Retrying post {} to channel {} (attempt {}/{})", 
              post.id, channel.id, failed_post.retry_count + 1, failed_post.max_retries);
        
        // Attempt to publish
        match publish_to_channel(pool, &post, &channel, channel_data).await {
            Ok(_) => {
                info!("Successfully retried post {} to channel {}", post.id, channel.id);
                // Update status to success
                let now = timestamp::now_i64();
                sqlx::query!(
                    "UPDATE published_posts SET status = 'success', updated_at = ? WHERE id = ?",
                    now,
                    failed_post.id
                )
                .execute(pool.inner())
                .await?;
            }
            Err(e) => {
                error!(?e, "Retry failed for post {} to channel {}", post.id, channel.id);
                
                // Update retry count and next retry time
                let now = timestamp::now();
                let is_transient = is_transient_error(&e);
                if is_transient {
                    let new_retry_count = failed_post.retry_count + 1;
                    if new_retry_count < failed_post.max_retries {
                        let next_retry_at = calculate_next_retry_time(new_retry_count) as i64;
                        published_posts::update_retry_info(
                            pool,
                            &failed_post.id,
                            new_retry_count,
                            Some(now),
                            Some(next_retry_at as u64),
                        ).await?;
                    } else {
                        // Max retries reached
                        published_posts::update_retry_info(
                            pool,
                            &failed_post.id,
                            new_retry_count,
                            Some(now),
                            None,
                        ).await?;
                        warn!("Post {} reached max retries ({}) for channel {}", 
                              post.id, failed_post.max_retries, channel.id);
                    }
                } else {
                    // Permanent error - don't retry
                    published_posts::update_retry_info(
                        pool,
                        &failed_post.id,
                        failed_post.retry_count,
                        Some(now),
                        None,
                    ).await?;
                }
            }
        }
    }
    
    Ok(())
}

/// Process due posts and publish them
pub async fn process_due_posts(pool: &AppPool) -> Result<(), anyhow::Error> {
    let due_posts = get_due_posts(pool).await?;

    if due_posts.is_empty() {
        return Ok(());
    }

    info!("Found {} posts due for publishing", due_posts.len());

    for (post, post_channels, _schedule_time) in due_posts {
        // Get channel-specific data for each channel
        let post_channels_data = posts::get_post_channels(pool, &post.id, &post.user_id).await?;
        
        let mut publish_errors = Vec::new();
        
        // Publish to each channel
        for channel in &post_channels {
            let channel_data = post_channels_data.iter()
                .find(|pc| pc.channel_id == channel.id)
                .and_then(|pc| pc.channel_specific_data.as_ref());

            match publish_to_channel(pool, &post, channel, channel_data).await {
                Ok(_) => {
                    info!("Successfully published post {} to channel {}", post.id, channel.id);
                }
                Err(e) => {
                    error!(?e, "Failed to publish post {} to channel {}", post.id, channel.id);
                    
                    // Record failed publish with retry info if transient
                    let error_msg = format!("{:?}", e);
                    let is_transient = is_transient_error(&e);
                    
                    if is_transient {
                        // Find existing failed record or create new one
                        if let Err(record_err) = record_failed_publish_with_retry(
                            pool,
                            &post.id,
                            &channel.id,
                            &post.user_id,
                            &error_msg,
                        ).await {
                            warn!(?record_err, "Failed to record failed publish with retry info");
                        }
                    } else {
                        // Permanent error - just record it, no retry
                        if let Err(record_err) = published_posts::record_published_post(
                            pool,
                            &post.id,
                            &channel.id,
                            &post.user_id,
                            None,
                            "failed",
                            Some(&error_msg),
                        ).await {
                            warn!(?record_err, "Failed to record failed publish in history");
                        }
                    }
                    
                    publish_errors.push((channel.id.clone(), e));
                }
            }
        }

        // Only remove from scheduled_posts if all channels succeeded
        // TODO: Consider partial success handling
        if publish_errors.is_empty() {
            mark_post_as_published(pool, &post.id).await?;
            info!("Marked post {} as published", post.id);
        } else {
            warn!("Post {} had {} publishing errors, keeping in scheduled_posts", post.id, publish_errors.len());
        }
    }

    Ok(())
}

/// Start the scheduler task that runs periodically
pub async fn start_scheduler(pool: AppPool) {
    info!("Starting scheduler service");
    
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(60)); // Check every minute
        
        loop {
            interval.tick().await;
            
            // Process due posts
            if let Err(e) = process_due_posts(&pool).await {
                error!(?e, "Error processing due posts");
            }
            
            // Retry failed posts
            if let Err(e) = retry_failed_posts(&pool).await {
                error!(?e, "Error retrying failed posts");
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::SqlitePool;
    use anyhow::Context;
    use crate::test_utils::db_fixtures;

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_due_posts(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        // Setup
        let user_id = "user_1";
        let channel_id = "channel_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await
            .context("Database operation failed")?;
        db_fixtures::create_test_channel(
            &pool,
            channel_id,
            user_id,
            "Test Channel",
            "Instagram",
            Some("token"),
            Some("ig_user_id"),
        ).await.context("Database operation failed")?;

        let now = db_fixtures::current_timestamp();
        
        // Create a post scheduled in the past (due)
        db_fixtures::create_test_post(
            &pool,
            "post_1",
            user_id,
            Some("https://example.com/image.jpg"),
            "Due post",
            vec![],
            None,
            "image",
            vec![channel_id.to_string()],
            Some(now - 3600), // 1 hour ago
        ).await.context("Database operation failed")?;

        // Create a post scheduled in the future (not due)
        db_fixtures::create_test_post(
            &pool,
            "post_2",
            user_id,
            Some("https://example.com/image2.jpg"),
            "Future post",
            vec![],
            None,
            "image",
            vec![channel_id.to_string()],
            Some(now + 3600), // 1 hour from now
        ).await.context("Database operation failed")?;

        // Test
        let result = get_due_posts(&pool).await.context("Database operation failed")?;
        
        // Should only return post_1
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].0.id, "post_1");

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_due_posts_empty(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        // Test with no scheduled posts
        let result = get_due_posts(&pool).await.context("Database operation failed")?;
        assert_eq!(result.len(), 0);

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_due_posts_with_multiple_channels(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        // Setup
        let user_id = "user_1";
        let channel1_id = "channel_1";
        let channel2_id = "channel_2";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await
            .context("Database operation failed")?;
        db_fixtures::create_test_channel(
            &pool,
            channel1_id,
            user_id,
            "Channel 1",
            "Instagram",
            Some("token1"),
            Some("ig_user_id1"),
        ).await.context("Database operation failed")?;
        db_fixtures::create_test_channel(
            &pool,
            channel2_id,
            user_id,
            "Channel 2",
            "Instagram",
            Some("token2"),
            Some("ig_user_id2"),
        ).await.context("Database operation failed")?;

        let now = db_fixtures::current_timestamp();
        
        // Create a post with multiple channels
        db_fixtures::create_test_post(
            &pool,
            "post_1",
            user_id,
            Some("https://example.com/image.jpg"),
            "Multi-channel post",
            vec![],
            None,
            "image",
            vec![channel1_id.to_string(), channel2_id.to_string()],
            Some(now - 3600),
        ).await.context("Database operation failed")?;

        // Test
        let result = get_due_posts(&pool).await.context("Database operation failed")?;
        
        assert_eq!(result.len(), 1);
        let (post, channels, _) = &result[0];
        assert_eq!(post.id, "post_1");
        assert_eq!(channels.len(), 2);
        assert!(channels.iter().any(|c| c.id == channel1_id));
        assert!(channels.iter().any(|c| c.id == channel2_id));

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_due_posts_orders_by_schedule_time(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        // Setup
        let user_id = "user_1";
        let channel_id = "channel_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await
            .context("Database operation failed")?;
        db_fixtures::create_test_channel(
            &pool,
            channel_id,
            user_id,
            "Test Channel",
            "Instagram",
            Some("token"),
            Some("ig_user_id"),
        ).await.context("Database operation failed")?;

        let now = db_fixtures::current_timestamp();
        
        // Create posts with different schedule times
        db_fixtures::create_test_post(
            &pool,
            "post_later",
            user_id,
            Some("https://example.com/image1.jpg"),
            "Later post",
            vec![],
            None,
            "image",
            vec![channel_id.to_string()],
            Some(now - 100), // More recent
        ).await.context("Database operation failed")?;

        db_fixtures::create_test_post(
            &pool,
            "post_earlier",
            user_id,
            Some("https://example.com/image2.jpg"),
            "Earlier post",
            vec![],
            None,
            "image",
            vec![channel_id.to_string()],
            Some(now - 200), // Older
        ).await.context("Database operation failed")?;

        // Test
        let result = get_due_posts(&pool).await.context("Database operation failed")?;
        
        // Should be ordered by schedule_time ASC (earliest first)
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].0.id, "post_earlier");
        assert_eq!(result[1].0.id, "post_later");

        Ok(())
    }
}
