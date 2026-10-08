use crate::types::{Post, PostChannel, Channel, ChannelType};
use crate::db::AppPool;
use anyhow::Error;
use serde_json;
use sqlx::Row;

pub async fn get_post(pool: &AppPool, id: &str, user_id: &str) -> Result<Option<Post>, Error> {
    let sqlite_pool = pool.inner();
    let row = sqlx::query(
        "SELECT id, user_id, media_url, caption, tags, location, media_type, status, created_at, updated_at FROM posts WHERE id = ? AND user_id = ?",
    )
    .bind(id)
    .bind(user_id)
    .fetch_optional(sqlite_pool)
    .await?;

    if let Some(row) = row {
        let tags_json: String = row.try_get("tags")?;
        let tags: Vec<String> = serde_json::from_str(&tags_json).unwrap_or_default();
        let status_str: String = row.try_get("status")?;
        let status = crate::types::PostStatus::parse(&status_str);
        Ok(Some(Post {
            id: row.try_get("id")?,
            user_id: row.try_get("user_id")?,
            media_url: row.try_get("media_url")?,
            caption: row.try_get("caption")?,
            tags,
            location: row.try_get("location")?,
            media_type: row.try_get("media_type")?,
            status,
            created_at: row.try_get::<i64, _>("created_at")? as u64,
            updated_at: row.try_get::<i64, _>("updated_at")? as u64,
        }))
    } else {
        Ok(None)
    }
}

pub async fn list_scheduled_posts(pool: &AppPool, user_id: &str) -> Result<Vec<(Post, Vec<Channel>, Option<u64>)>, Error> {
    let sqlite_pool = pool.inner();
    // Get all scheduled posts with their channels for the user
    let rows = sqlx::query(
        r#"
        SELECT 
            p.id, p.user_id, p.media_url, p.caption, p.tags, p.location, p.media_type, p.status, p.created_at, p.updated_at,
            sp.schedule_time as schedule_time,
            c.id as channel_id, c.user_id as channel_user_id, c.name as channel_name, c.channel_type, c.created_at as channel_created_at, c.updated_at as channel_updated_at
        FROM posts p
        LEFT JOIN scheduled_posts sp ON p.id = sp.post_id
        LEFT JOIN post_channels pc ON p.id = pc.post_id
        LEFT JOIN channels c ON pc.channel_id = c.id AND c.user_id = p.user_id
        WHERE p.user_id = ?
        ORDER BY COALESCE(sp.schedule_time, p.created_at) DESC
        "#,
    )
    .bind(user_id)
    .fetch_all(sqlite_pool)
    .await?;

    // Group by post_id
    use std::collections::HashMap;
    let mut posts_map: HashMap<String, (Post, Vec<Channel>, Option<u64>)> = HashMap::new();

    for row in rows {
        let post_id: String = row.try_get("id")?;
        
        if !posts_map.contains_key(&post_id) {
            let tags_json: String = row.try_get("tags")?;
            let tags: Vec<String> = serde_json::from_str(&tags_json).unwrap_or_default();
            let status_str: String = row.try_get("status")?;
            let status = crate::types::PostStatus::parse(&status_str);
            let post = Post {
                id: post_id.clone(),
                user_id: row.try_get("user_id")?,
                media_url: row.try_get("media_url")?,
                caption: row.try_get("caption")?,
                tags,
                location: row.try_get("location")?,
                media_type: row.try_get("media_type")?,
                status,
                created_at: row.try_get::<i64, _>("created_at")? as u64,
                updated_at: row.try_get::<i64, _>("updated_at")? as u64,
            };
            let schedule_time = row
                .try_get::<Option<i64>, _>("schedule_time")?
                .map(|t| t as u64);
            posts_map.insert(post_id.clone(), (post, Vec::new(), schedule_time));
        }

        let channel_id: Option<String> = row.try_get("channel_id")?;
        if let Some(channel_id) = channel_id {
            let channel_type_str: Option<String> = row.try_get("channel_type")?;
            let channel_type = ChannelType::parse(channel_type_str.as_deref().unwrap_or("Instagram"));
            let channel = Channel {
                id: channel_id,
                user_id: row.try_get::<Option<String>, _>("channel_user_id")?.unwrap_or_default(),
                name: row.try_get::<Option<String>, _>("channel_name")?.unwrap_or_default(),
                channel_type,
                created_at: row
                    .try_get::<Option<i64>, _>("channel_created_at")?
                    .unwrap_or(0) as u64,
                updated_at: row
                    .try_get::<Option<i64>, _>("channel_updated_at")?
                    .unwrap_or(0) as u64,
            };
            if let Some((_, channels, _)) = posts_map.get_mut(&post_id) {
                if !channels.iter().any(|c| c.id == channel.id) {
                    channels.push(channel);
                }
            }
        }
    }

    Ok(posts_map.into_values().collect())
}

/// List scheduled posts for a specific channel
pub async fn list_posts_for_channel(
    pool: &AppPool,
    user_id: &str,
    channel_id: &str,
) -> Result<Vec<(Post, Option<u64>)>, Error> {
    let sqlite_pool = pool.inner();
    // Get all scheduled posts for the specific channel
    let rows = sqlx::query(
        r#"
        SELECT 
            p.id, p.user_id, p.media_url, p.caption, p.tags, p.location, p.media_type, p.status, p.created_at, p.updated_at,
            sp.schedule_time as schedule_time
        FROM posts p
        INNER JOIN post_channels pc ON p.id = pc.post_id AND pc.channel_id = ?
        LEFT JOIN scheduled_posts sp ON p.id = sp.post_id
        WHERE p.user_id = ? AND (p.status = 'scheduled' OR p.status = 'draft')
        ORDER BY COALESCE(sp.schedule_time, p.created_at) DESC
        "#,
    )
    .bind(channel_id)
    .bind(user_id)
    .fetch_all(sqlite_pool)
    .await?;

    let mut posts = Vec::new();
    for row in rows {
        let tags_json: String = row.try_get("tags")?;
        let tags: Vec<String> = serde_json::from_str(&tags_json).unwrap_or_default();
        let status_str: String = row.try_get("status")?;
        let status = crate::types::PostStatus::parse(&status_str);
        let post = Post {
            id: row.try_get("id")?,
            user_id: row.try_get("user_id")?,
            media_url: row.try_get("media_url")?,
            caption: row.try_get("caption")?,
            tags,
            location: row.try_get("location")?,
            media_type: row.try_get("media_type")?,
            status,
            created_at: row.try_get::<i64, _>("created_at")? as u64,
            updated_at: row.try_get::<i64, _>("updated_at")? as u64,
        };
        let schedule_time = row
            .try_get::<Option<i64>, _>("schedule_time")?
            .map(|t| t as u64);
        posts.push((post, schedule_time));
    }

    Ok(posts)
}

/// List all draft posts for a user
pub async fn list_draft_posts(pool: &AppPool, user_id: &str) -> Result<Vec<(Post, Vec<Channel>)>, Error> {
    let sqlite_pool = pool.inner();
    let rows = sqlx::query(
        r#"
        SELECT 
            p.id, p.user_id, p.media_url, p.caption, p.tags, p.location, p.media_type, p.status, p.created_at, p.updated_at,
            c.id as channel_id, c.user_id as channel_user_id, c.name as channel_name, c.channel_type, c.created_at as channel_created_at, c.updated_at as channel_updated_at
        FROM posts p
        LEFT JOIN post_channels pc ON p.id = pc.post_id
        LEFT JOIN channels c ON pc.channel_id = c.id AND c.user_id = p.user_id
        WHERE p.user_id = ? AND p.status = 'draft'
        ORDER BY p.updated_at DESC
        "#,
    )
    .bind(user_id)
    .fetch_all(sqlite_pool)
    .await?;

    // Group by post_id
    use std::collections::HashMap;
    let mut posts_map: HashMap<String, (Post, Vec<Channel>)> = HashMap::new();

    for row in rows {
        let post_id: String = row.try_get("id")?;
        
        if !posts_map.contains_key(&post_id) {
            let tags_json: String = row.try_get("tags")?;
            let tags: Vec<String> = serde_json::from_str(&tags_json).unwrap_or_default();
            let status_str: String = row.try_get("status")?;
            let status = crate::types::PostStatus::parse(&status_str);
            let post = Post {
                id: post_id.clone(),
                user_id: row.try_get("user_id")?,
                media_url: row.try_get("media_url")?,
                caption: row.try_get("caption")?,
                tags,
                location: row.try_get("location")?,
                media_type: row.try_get("media_type")?,
                status,
                created_at: row.try_get::<i64, _>("created_at")? as u64,
                updated_at: row.try_get::<i64, _>("updated_at")? as u64,
            };
            posts_map.insert(post_id.clone(), (post, Vec::new()));
        }

        let channel_id: Option<String> = row.try_get("channel_id")?;
        if let Some(channel_id) = channel_id {
            let channel_type_str: Option<String> = row.try_get("channel_type")?;
            let channel_type = ChannelType::parse(channel_type_str.as_deref().unwrap_or("Instagram"));
            let channel = Channel {
                id: channel_id,
                user_id: row.try_get::<Option<String>, _>("channel_user_id")?.unwrap_or_default(),
                name: row.try_get::<Option<String>, _>("channel_name")?.unwrap_or_default(),
                channel_type,
                created_at: row
                    .try_get::<Option<i64>, _>("channel_created_at")?
                    .unwrap_or(0) as u64,
                updated_at: row
                    .try_get::<Option<i64>, _>("channel_updated_at")?
                    .unwrap_or(0) as u64,
            };
            if let Some((_, channels)) = posts_map.get_mut(&post_id) {
                if !channels.iter().any(|c| c.id == channel.id) {
                    channels.push(channel);
                }
            }
        }
    }

    Ok(posts_map.into_values().collect())
}

pub async fn create_post(
    pool: &AppPool,
    post: Post,
    channel_ids: Vec<String>,
    channel_specific_data: Vec<(String, serde_json::Value)>,
    schedule_time: Option<u64>,
) -> Result<Post, Error> {
    // Verify all channels belong to the user before starting transaction
    crate::store::channels::verify_channel_ownership(pool, &channel_ids, &post.user_id).await?;

    let mut tx = pool.begin().await?;

    // Insert post
    let tags_json = serde_json::to_string(&post.tags)?;
    let status_str = post.status.as_str();
    let created_at_i64 = post.created_at as i64;
    let updated_at_i64 = post.updated_at as i64;
    sqlx::query(
        "INSERT INTO posts (id, user_id, media_url, caption, tags, location, media_type, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&post.id)
    .bind(&post.user_id)
    .bind(&post.media_url)
    .bind(&post.caption)
    .bind(tags_json)
    .bind(&post.location)
    .bind(&post.media_type)
    .bind(status_str)
    .bind(created_at_i64)
    .bind(updated_at_i64)
    .execute(&mut *tx)
    .await?;

    // Insert post_channels
    let created_at_i64 = post.created_at as i64;
    let updated_at_i64 = post.updated_at as i64;
    for channel_id in &channel_ids {
        let channel_data = channel_specific_data.iter()
            .find(|(id, _)| id == channel_id)
            .map(|(_, data)| serde_json::to_string(data))
            .transpose()?
            .unwrap_or_else(|| "{}".to_string());
        
        sqlx::query(
            "INSERT INTO post_channels (post_id, channel_id, channel_specific_data, created_at, updated_at) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&post.id)
        .bind(channel_id)
        .bind(channel_data)
        .bind(created_at_i64)
        .bind(updated_at_i64)
        .execute(&mut *tx)
        .await?;
    }

    // Insert/update scheduled_post if schedule_time is provided and status is Scheduled
    if let Some(sched_time) = schedule_time {
        let scheduled_id = format!("{}_scheduled", post.id);
        let sched_time_i64 = sched_time as i64;
        let created_at_i64 = post.created_at as i64;
        let updated_at_i64 = post.updated_at as i64;
        sqlx::query(
            "INSERT INTO scheduled_posts (id, post_id, schedule_time, created_at, updated_at) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&scheduled_id)
        .bind(&post.id)
        .bind(sched_time_i64)
        .bind(created_at_i64)
        .bind(updated_at_i64)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok(post)
}

pub async fn update_post(
    pool: &AppPool,
    post: Post,
    channel_ids: Vec<String>,
    channel_specific_data: Vec<(String, serde_json::Value)>,
    schedule_time: Option<u64>,
    user_id: &str,
) -> Result<Post, Error> {
    let mut tx = pool.begin().await?;

    // Verify post belongs to user
    let existing = sqlx::query("SELECT id FROM posts WHERE id = ? AND user_id = ?")
        .bind(&post.id)
        .bind(user_id)
        .fetch_optional(&mut *tx)
        .await?;

    if existing.is_none() {
        return Err(anyhow::anyhow!("Post not found or access denied"));
    }

    // Verify all channels belong to the user before updating
    crate::store::channels::verify_channel_ownership(pool, &channel_ids, user_id).await?;

    // Update post
    let tags_json = serde_json::to_string(&post.tags)?;
    let status_str = post.status.as_str();
    let updated_at_i64 = post.updated_at as i64;
    sqlx::query(
        "UPDATE posts SET media_url = ?, caption = ?, tags = ?, location = ?, media_type = ?, status = ?, updated_at = ? WHERE id = ? AND user_id = ?",
    )
    .bind(&post.media_url)
    .bind(&post.caption)
    .bind(tags_json)
    .bind(&post.location)
    .bind(&post.media_type)
    .bind(status_str)
    .bind(updated_at_i64)
    .bind(&post.id)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;

    // Delete existing post_channels
    sqlx::query("DELETE FROM post_channels WHERE post_id = ?")
        .bind(&post.id)
        .execute(&mut *tx)
        .await?;

    // Insert new post_channels
    let created_at_i64 = post.created_at as i64;
    let updated_at_i64 = post.updated_at as i64;
    for channel_id in &channel_ids {
        let channel_data = channel_specific_data.iter()
            .find(|(id, _)| id == channel_id)
            .map(|(_, data)| serde_json::to_string(data))
            .transpose()?
            .unwrap_or_else(|| "{}".to_string());
        
        sqlx::query(
            "INSERT INTO post_channels (post_id, channel_id, channel_specific_data, created_at, updated_at) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&post.id)
        .bind(channel_id)
        .bind(channel_data)
        .bind(created_at_i64)
        .bind(updated_at_i64)
        .execute(&mut *tx)
        .await?;
    }

    // Update or insert scheduled_post
    if let Some(sched_time) = schedule_time {
        let scheduled_id = format!("{}_scheduled", post.id);
        // Check if exists first
        let exists = sqlx::query("SELECT id FROM scheduled_posts WHERE post_id = ?")
            .bind(&post.id)
            .fetch_optional(&mut *tx)
            .await?;

        let sched_time_i64 = sched_time as i64;
        let created_at_i64 = post.created_at as i64;
        let updated_at_i64 = post.updated_at as i64;
        if exists.is_some() {
            sqlx::query("UPDATE scheduled_posts SET schedule_time = ?, updated_at = ? WHERE post_id = ?")
                .bind(sched_time_i64)
                .bind(updated_at_i64)
                .bind(&post.id)
                .execute(&mut *tx)
                .await?;
        } else {
            sqlx::query(
                "INSERT INTO scheduled_posts (id, post_id, schedule_time, created_at, updated_at) VALUES (?, ?, ?, ?, ?)",
            )
            .bind(&scheduled_id)
            .bind(&post.id)
            .bind(sched_time_i64)
            .bind(created_at_i64)
            .bind(updated_at_i64)
            .execute(&mut *tx)
            .await?;
        }
    } else {
        // Remove scheduled_post if schedule_time is None
        sqlx::query("DELETE FROM scheduled_posts WHERE post_id = ?")
            .bind(&post.id)
            .execute(&mut *tx)
            .await?;
    }

    tx.commit().await?;
    Ok(post)
}

/// Schedule a post for immediate publishing (Publish Now).
/// Adds/updates the post in scheduled_posts with schedule_time=now and sets status to scheduled.
pub async fn schedule_post_now(pool: &AppPool, post_id: &str, user_id: &str) -> Result<(), Error> {
    let now = crate::utils::timestamp::now_i64();

    // Verify post has at least one channel (scheduler won't pick up posts with no channels)
    let channel_count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM post_channels WHERE post_id = ?")
        .bind(post_id)
        .fetch_one(pool.inner())
        .await?;
    if channel_count.0 == 0 {
        return Err(anyhow::anyhow!(
            "Post has no channels. Edit the post and select at least one channel to publish to."
        ));
    }

    // Verify post exists and belongs to user
    let existing = sqlx::query("SELECT id, created_at FROM posts WHERE id = ? AND user_id = ?")
        .bind(post_id)
        .bind(user_id)
        .fetch_optional(pool.inner())
        .await?;

    let (_, created_at_i64) = match existing {
        Some(row) => (
            row.try_get::<String, _>("id")?,
            row.try_get::<i64, _>("created_at")?,
        ),
        None => return Err(anyhow::anyhow!("Post not found or access denied")),
    };

    // Update post status to scheduled
    sqlx::query("UPDATE posts SET status = 'scheduled', updated_at = ? WHERE id = ? AND user_id = ?")
        .bind(now)
        .bind(post_id)
        .bind(user_id)
        .execute(pool.inner())
        .await?;

    // Insert or update scheduled_posts
    let scheduled_id = format!("{}_scheduled", post_id);
    let exists = sqlx::query("SELECT id FROM scheduled_posts WHERE post_id = ?")
        .bind(post_id)
        .fetch_optional(pool.inner())
        .await?;

    if exists.is_some() {
        sqlx::query("UPDATE scheduled_posts SET schedule_time = ?, updated_at = ? WHERE post_id = ?")
            .bind(now)
            .bind(now)
            .bind(post_id)
            .execute(pool.inner())
            .await?;
    } else {
        sqlx::query(
            "INSERT INTO scheduled_posts (id, post_id, schedule_time, created_at, updated_at) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&scheduled_id)
        .bind(post_id)
        .bind(now)
        .bind(created_at_i64)
        .bind(now)
        .execute(pool.inner())
        .await?;
    }

    Ok(())
}

pub async fn get_post_channels(pool: &AppPool, post_id: &str, user_id: &str) -> Result<Vec<PostChannel>, Error> {
    let sqlite_pool = pool.inner();
    let rows = sqlx::query(
        r#"
        SELECT pc.post_id, pc.channel_id, pc.channel_specific_data 
        FROM post_channels pc
        INNER JOIN posts p ON pc.post_id = p.id
        WHERE pc.post_id = ? AND p.user_id = ?
        "#,
    )
    .bind(post_id)
    .bind(user_id)
    .fetch_all(sqlite_pool)
    .await?;

    let mut post_channels = Vec::new();
    for row in rows {
        let channel_specific_data: Option<String> = row.try_get("channel_specific_data")?;
        let channel_data = if let Some(data) = channel_specific_data {
            Some(serde_json::from_str(&data)?)
        } else {
            None
        };
        post_channels.push(PostChannel {
            post_id: row.try_get("post_id")?,
            channel_id: row.try_get("channel_id")?,
            channel_specific_data: channel_data,
        });
    }

    Ok(post_channels)
}

/// Delete a post and all its related data
/// Note: published_posts records are preserved for history (post_id set to NULL via CASCADE)
pub async fn delete_post(
    pool: &AppPool,
    post_id: &str,
    user_id: &str,
    storage: Option<&dyn crate::services::file_storage::StorageBackend>,
) -> Result<(), Error> {
    let mut tx = pool.begin().await?;

    // Verify post belongs to user
    let existing = sqlx::query("SELECT id, media_url FROM posts WHERE id = ? AND user_id = ?")
        .bind(post_id)
        .bind(user_id)
        .fetch_optional(&mut *tx)
        .await?;

    if existing.is_none() {
        return Err(anyhow::anyhow!("Post not found or access denied"));
    }

    let post_media_url: Option<String> = existing.unwrap().try_get("media_url")?;

    // Delete scheduled_post if it exists (CASCADE should handle this, but explicit is clearer)
    sqlx::query("DELETE FROM scheduled_posts WHERE post_id = ?")
        .bind(post_id)
        .execute(&mut *tx)
        .await?;

    // Delete post_channels (CASCADE should handle this too)
    sqlx::query("DELETE FROM post_channels WHERE post_id = ?")
        .bind(post_id)
        .execute(&mut *tx)
        .await?;

    // Delete the post itself
    sqlx::query("DELETE FROM posts WHERE id = ? AND user_id = ?")
        .bind(post_id)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    // Optionally: Clean up media file if not used by other posts
    // Note: published_posts records are preserved with post_id set to NULL
    if let Some(media_url) = post_media_url {
        if let Some(storage_backend) = storage {
            // Check if any other posts use this media file
            let other_posts_row = sqlx::query("SELECT COUNT(*) as count FROM posts WHERE media_url = ?")
                .bind(&media_url)
                .fetch_one(pool.inner())
                .await?;
            let other_posts_count: i64 = other_posts_row.try_get("count")?;

            if other_posts_count == 0 {
                // No other posts use this file, safe to delete
                let storage_path = crate::services::file_storage::extract_storage_path(&media_url);
                if let Err(e) = storage_backend.delete(&storage_path).await {
                    tracing::warn!(?e, "Failed to delete media file from storage: {}", storage_path);
                    // Don't fail the deletion if file cleanup fails
                }
            }
        }
    }

    Ok(())
}

/// Verify that all post IDs belong to the user
/// Returns the list of valid post IDs that belong to the user
pub async fn verify_post_ownership_bulk(
    pool: &AppPool,
    post_ids: &[String],
    user_id: &str,
) -> Result<Vec<String>, Error> {
    if post_ids.is_empty() {
        return Ok(Vec::new());
    }

    // Use a parameterized query with IN clause
    // SQLite doesn't support arrays directly, so we need to build the query dynamically
    let placeholders = post_ids.iter().map(|_| "?").collect::<Vec<_>>().join(",");
    let query_str = format!(
        "SELECT id FROM posts WHERE id IN ({}) AND user_id = ?",
        placeholders
    );
    
    let mut query = sqlx::query_scalar::<_, String>(&query_str);
    for post_id in post_ids {
        query = query.bind(post_id);
    }
    query = query.bind(user_id);
    
    let sqlite_pool = pool.inner();
    let valid_post_ids: Vec<String> = query.fetch_all(sqlite_pool).await?;
    
    // Check if all requested post IDs are valid
    let valid_set: std::collections::HashSet<String> = valid_post_ids.iter().cloned().collect();
    let requested_set: std::collections::HashSet<String> = post_ids.iter().cloned().collect();
    
    if valid_set.len() != requested_set.len() {
        let invalid: Vec<String> = requested_set
            .difference(&valid_set)
            .cloned()
            .collect();
        return Err(anyhow::anyhow!(
            "Some posts do not belong to the user: {:?}",
            invalid
        ));
    }
    
    Ok(valid_post_ids)
}

/// Delete multiple posts for a user
/// Returns the number of posts successfully deleted
pub async fn bulk_delete_posts(
    pool: &AppPool,
    post_ids: &[String],
    user_id: &str,
    storage: Option<&dyn crate::services::file_storage::StorageBackend>,
) -> Result<usize, Error> {
    if post_ids.is_empty() {
        return Ok(0);
    }

    // Verify ownership of all posts (fail fast if any invalid)
    verify_post_ownership_bulk(pool, post_ids, user_id).await?;

    // Get media URLs for cleanup (before deletion)
    // Query each post individually to get media URLs (simpler than dynamic IN clause)
    let mut media_urls = Vec::new();
    for post_id in post_ids {
        let row = sqlx::query("SELECT media_url FROM posts WHERE id = ? AND user_id = ?")
            .bind(post_id)
            .bind(user_id)
            .fetch_optional(pool.inner())
            .await?;
        
        if let Some(row) = row {
            media_urls.push(row.try_get::<Option<String>, _>("media_url")?);
        }
    }

    let mut tx = pool.begin().await?;

    // Delete scheduled_posts entries
    let placeholders = post_ids.iter().map(|_| "?").collect::<Vec<_>>().join(",");
    let delete_scheduled_str = format!("DELETE FROM scheduled_posts WHERE post_id IN ({})", placeholders);
    let mut delete_scheduled_query = sqlx::query(&delete_scheduled_str);
    for post_id in post_ids {
        delete_scheduled_query = delete_scheduled_query.bind(post_id);
    }
    delete_scheduled_query.execute(&mut *tx).await?;

    // Delete post_channels entries
    let delete_channels_str = format!("DELETE FROM post_channels WHERE post_id IN ({})", placeholders);
    let mut delete_channels_query = sqlx::query(&delete_channels_str);
    for post_id in post_ids {
        delete_channels_query = delete_channels_query.bind(post_id);
    }
    delete_channels_query.execute(&mut *tx).await?;

    // Delete the posts themselves
    let delete_posts_str = format!("DELETE FROM posts WHERE id IN ({}) AND user_id = ?", placeholders);
    let mut delete_posts_query = sqlx::query(&delete_posts_str);
    for post_id in post_ids {
        delete_posts_query = delete_posts_query.bind(post_id);
    }
    delete_posts_query = delete_posts_query.bind(user_id);
    let result = delete_posts_query.execute(&mut *tx).await?;
    let deleted_count = result.rows_affected() as usize;

    tx.commit().await?;

    // Clean up orphaned media files (outside transaction)
    if let Some(storage_backend) = storage {
        for media_url in media_urls.into_iter().flatten() {
            // Check if any other posts use this media file
            let sqlite_pool = pool.inner();
            let other_posts_row = sqlx::query("SELECT COUNT(*) as count FROM posts WHERE media_url = ?")
                .bind(&media_url)
                .fetch_one(sqlite_pool)
                .await?;
            let other_posts_count: i64 = other_posts_row.try_get("count")?;

            if other_posts_count == 0 {
                // No other posts use this file, safe to delete
                let storage_path = crate::services::file_storage::extract_storage_path(&media_url);
                if let Err(e) = storage_backend.delete(&storage_path).await {
                    tracing::warn!(?e, "Failed to delete media file from storage: {}", storage_path);
                    // Don't fail the deletion if file cleanup fails
                }
            }
        }
    }

    Ok(deleted_count)
}

/// Update status of multiple posts
/// Returns the number of posts successfully updated
pub async fn bulk_update_post_status(
    pool: &AppPool,
    post_ids: &[String],
    user_id: &str,
    new_status: crate::types::PostStatus,
) -> Result<usize, Error> {
    if post_ids.is_empty() {
        return Ok(0);
    }

    // Verify ownership of all posts (fail fast if any invalid)
    verify_post_ownership_bulk(pool, post_ids, user_id).await?;

    let status_str = new_status.as_str();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;

    let mut tx = pool.begin().await?;

    // Update posts status
    let placeholders = post_ids.iter().map(|_| "?").collect::<Vec<_>>().join(",");
    let update_str = format!(
        "UPDATE posts SET status = ?, updated_at = ? WHERE id IN ({}) AND user_id = ?",
        placeholders
    );
    
    let mut update_query = sqlx::query(&update_str);
    update_query = update_query.bind(status_str).bind(now);
    for post_id in post_ids {
        update_query = update_query.bind(post_id);
    }
    update_query = update_query.bind(user_id);
    
    let result = update_query.execute(&mut *tx).await?;
    let updated_count = result.rows_affected() as usize;

    tx.commit().await?;

    Ok(updated_count)
}

/// Schedule multiple posts at a specific time
/// Returns the number of posts successfully scheduled
pub async fn bulk_schedule_posts(
    pool: &AppPool,
    post_ids: &[String],
    user_id: &str,
    schedule_time: u64,
) -> Result<usize, Error> {
    if post_ids.is_empty() {
        return Ok(0);
    }

    // Verify ownership of all posts (fail fast if any invalid)
    verify_post_ownership_bulk(pool, post_ids, user_id).await?;

    let status_str = crate::types::PostStatus::Scheduled.as_str();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let schedule_time_i64 = schedule_time as i64;

    let mut tx = pool.begin().await?;

    // Update posts status to 'scheduled'
    let placeholders = post_ids.iter().map(|_| "?").collect::<Vec<_>>().join(",");
    let update_str = format!(
        "UPDATE posts SET status = ?, updated_at = ? WHERE id IN ({}) AND user_id = ?",
        placeholders
    );
    
    let mut update_query = sqlx::query(&update_str);
    update_query = update_query.bind(status_str).bind(now);
    for post_id in post_ids {
        update_query = update_query.bind(post_id);
    }
    update_query = update_query.bind(user_id);
    
    update_query.execute(&mut *tx).await?;

    // Insert/update scheduled_posts for each post
    for post_id in post_ids {
        let scheduled_id = format!("{}_scheduled", post_id);
        
        // Check if scheduled_post already exists
        let exists = sqlx::query("SELECT id FROM scheduled_posts WHERE post_id = ?")
            .bind(post_id)
            .fetch_optional(&mut *tx)
            .await?;

        if exists.is_some() {
            // Update existing
            sqlx::query("UPDATE scheduled_posts SET schedule_time = ?, updated_at = ? WHERE post_id = ?")
                .bind(schedule_time_i64)
                .bind(now)
                .bind(post_id)
                .execute(&mut *tx)
                .await?;
        } else {
            // Insert new
            sqlx::query(
                "INSERT INTO scheduled_posts (id, post_id, schedule_time, created_at, updated_at) VALUES (?, ?, ?, ?, ?)",
            )
            .bind(&scheduled_id)
            .bind(post_id)
            .bind(schedule_time_i64)
            .bind(now)
            .bind(now)
            .execute(&mut *tx)
            .await?;
        }
    }

    tx.commit().await?;

    Ok(post_ids.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::SqlitePool;
    use anyhow::Context;
    use sqlx::Row;
    use crate::test_utils::db_fixtures;
    use crate::types::Post;

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_post(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        // Setup
        let user_id = "user_1";
        let post_id = "post_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;
        db_fixtures::create_test_post(
            &pool,
            post_id,
            user_id,
            Some("https://example.com/image.jpg"),
            "Test caption",
            vec!["tag1".to_string(), "tag2".to_string()],
            Some("Test Location"),
            "image",
            vec![],
            None,
        ).await?;

        // Test
        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        let result = get_post(&app_pool, post_id, user_id).await?;
        
        assert!(result.is_some());
        let post = result.unwrap();
        assert_eq!(post.id, post_id);
        assert_eq!(post.user_id, user_id);
        assert_eq!(post.caption, "Test caption");
        assert_eq!(post.tags, vec!["tag1", "tag2"]);
        assert_eq!(post.location, Some("Test Location".to_string()));

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_post_not_found(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;

        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        let result = get_post(&app_pool, "nonexistent", user_id).await?;
        assert!(result.is_none());

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_post_wrong_user(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        // Setup
        let user1_id = "user_1";
        let user2_id = "user_2";
        let post_id = "post_1";
        db_fixtures::create_test_user(&pool, user1_id, "user1@example.com", "password").await?;
        db_fixtures::create_test_user(&pool, user2_id, "user2@example.com", "password").await?;
        db_fixtures::create_test_post(
            &pool,
            post_id,
            user1_id,
            Some("https://example.com/image.jpg"),
            "Test caption",
            vec![],
            None,
            "image",
            vec![],
            None,
        ).await?;

        // Test - user2 should not see user1's post
        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        let result = get_post(&app_pool, post_id, user2_id).await?;
        assert!(result.is_none());

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_create_post(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        // Setup
        let user_id = "user_1";
        let channel_id = "channel_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;
        db_fixtures::create_test_channel(
            &pool,
            channel_id,
            user_id,
            "Test Channel",
            "Instagram",
            Some("token"),
            Some("ig_user_id"),
        ).await?;

        let now = db_fixtures::current_timestamp();
        let post = Post {
            id: "post_1".to_string(),
            user_id: user_id.to_string(),
            media_url: Some("https://example.com/image.jpg".to_string()),
            caption: "Test caption".to_string(),
            tags: vec!["tag1".to_string()],
            location: Some("Location".to_string()),
            media_type: "image".to_string(),
            status: crate::types::PostStatus::Draft,
            created_at: now,
            updated_at: now,
        };

        // Test
        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        let result = create_post(
            &app_pool,
            post,
            vec![channel_id.to_string()],
            vec![],
            None,
        ).await;

        assert!(result.is_ok());
        let created = result.unwrap();
        assert_eq!(created.id, "post_1");

        // Verify in database
        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        let db_post = get_post(&app_pool, "post_1", user_id).await?;
        assert!(db_post.is_some());

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_create_post_with_schedule(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        // Setup
        let user_id = "user_1";
        let channel_id = "channel_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;
        db_fixtures::create_test_channel(
            &pool,
            channel_id,
            user_id,
            "Test Channel",
            "Instagram",
            Some("token"),
            Some("ig_user_id"),
        ).await?;

        let now = db_fixtures::current_timestamp();
        let schedule_time = now + 3600; // 1 hour from now
        let post = Post {
            id: "post_1".to_string(),
            user_id: user_id.to_string(),
            media_url: Some("https://example.com/image.jpg".to_string()),
            caption: "Test caption".to_string(),
            tags: vec![],
            location: None,
            media_type: "image".to_string(),
            status: crate::types::PostStatus::Scheduled,
            created_at: now,
            updated_at: now,
        };

        // Test
        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        let result = create_post(
            &app_pool,
            post,
            vec![channel_id.to_string()],
            vec![],
            Some(schedule_time),
        ).await;

        assert!(result.is_ok());

        // Verify scheduled_post was created
        let scheduled_row = sqlx::query("SELECT schedule_time FROM scheduled_posts WHERE post_id = ?")
            .bind("post_1")
            .fetch_optional(&pool)
            .await
            .context("Database error")?;
        
        assert!(scheduled_row.is_some());
        let scheduled_row = scheduled_row.unwrap();
        let scheduled_time_db: i64 = scheduled_row.try_get("schedule_time").context("Database error")?;
        assert_eq!(scheduled_time_db, schedule_time as i64);

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_update_post(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        // Setup
        let user_id = "user_1";
        let channel_id = "channel_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;
        db_fixtures::create_test_channel(
            &pool,
            channel_id,
            user_id,
            "Test Channel",
            "Instagram",
            Some("token"),
            Some("ig_user_id"),
        ).await?;
        db_fixtures::create_test_post(
            &pool,
            "post_1",
            user_id,
            Some("https://example.com/image.jpg"),
            "Old caption",
            vec![],
            None,
            "image",
            vec![channel_id.to_string()],
            None,
        ).await?;

        let now = db_fixtures::current_timestamp();
        let updated_post = Post {
            id: "post_1".to_string(),
            user_id: user_id.to_string(),
            media_url: Some("https://example.com/new_image.jpg".to_string()),
            caption: "New caption".to_string(),
            tags: vec!["new_tag".to_string()],
            location: Some("New Location".to_string()),
            media_type: "image".to_string(),
            status: crate::types::PostStatus::Draft,
            created_at: now - 3600, // Keep original
            updated_at: now,
        };

        // Test
        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        let result = update_post(
            &app_pool,
            updated_post,
            vec![channel_id.to_string()],
            vec![],
            None,
            user_id,
        ).await;

        assert!(result.is_ok());

        // Verify update
        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        let db_post = get_post(&app_pool, "post_1", user_id).await?;
        assert!(db_post.is_some());
        let post = db_post.unwrap();
        assert_eq!(post.caption, "New caption");
        assert_eq!(post.tags, vec!["new_tag"]);

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_list_scheduled_posts(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        // Setup
        let user_id = "user_1";
        let channel_id = "channel_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;
        db_fixtures::create_test_channel(
            &pool,
            channel_id,
            user_id,
            "Test Channel",
            "Instagram",
            Some("token"),
            Some("ig_user_id"),
        ).await?;
        
        let now = db_fixtures::current_timestamp();
        db_fixtures::create_test_post(
            &pool,
            "post_1",
            user_id,
            Some("https://example.com/image.jpg"),
            "Caption 1",
            vec![],
            None,
            "image",
            vec![channel_id.to_string()],
            Some(now + 3600),
        ).await?;
        
        db_fixtures::create_test_post(
            &pool,
            "post_2",
            user_id,
            Some("https://example.com/image2.jpg"),
            "Caption 2",
            vec![],
            None,
            "image",
            vec![channel_id.to_string()],
            None,
        ).await?;

        // Test
        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        let result = list_scheduled_posts(&app_pool, user_id).await?;
        
        // Should return both posts (scheduled and unscheduled)
        assert!(result.len() >= 2);

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_post_channels(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        // Setup
        let user_id = "user_1";
        let channel1_id = "channel_1";
        let channel2_id = "channel_2";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;
        db_fixtures::create_test_channel(
            &pool,
            channel1_id,
            user_id,
            "Channel 1",
            "Instagram",
            Some("token1"),
            Some("ig_user_id1"),
        ).await?;
        db_fixtures::create_test_channel(
            &pool,
            channel2_id,
            user_id,
            "Channel 2",
            "Instagram",
            Some("token2"),
            Some("ig_user_id2"),
        ).await?;
        
        db_fixtures::create_test_post(
            &pool,
            "post_1",
            user_id,
            Some("https://example.com/image.jpg"),
            "Caption",
            vec![],
            None,
            "image",
            vec![channel1_id.to_string(), channel2_id.to_string()],
            None,
        ).await?;

        // Test
        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        let result = get_post_channels(&app_pool, "post_1", user_id).await?;
        
        assert_eq!(result.len(), 2);
        assert!(result.iter().any(|pc| pc.channel_id == channel1_id));
        assert!(result.iter().any(|pc| pc.channel_id == channel2_id));

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_delete_post(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        // Setup
        let user_id = "user_1";
        let channel_id = "channel_1";
        let post_id = "post_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;
        db_fixtures::create_test_channel(
            &pool,
            channel_id,
            user_id,
            "Test Channel",
            "Instagram",
            Some("token"),
            Some("ig_user_id"),
        ).await?;
        db_fixtures::create_test_post(
            &pool,
            post_id,
            user_id,
            Some("https://example.com/image.jpg"),
            "Test caption",
            vec![],
            None,
            "image",
            vec![channel_id.to_string()],
            Some(db_fixtures::current_timestamp() + 3600),
        ).await?;

        // Verify post exists
        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        let post = get_post(&app_pool, post_id, user_id).await?;
        assert!(post.is_some());

        // Delete the post
        delete_post(&app_pool, post_id, user_id, None).await?;

        // Verify post is deleted
        let post_after = get_post(&app_pool, post_id, user_id).await?;
        assert!(post_after.is_none());

        // Verify scheduled_post is deleted
        let scheduled = sqlx::query("SELECT id FROM scheduled_posts WHERE post_id = ?")
            .bind(post_id)
            .fetch_optional(&pool)
            .await
            .context("Database error")?;
        assert!(scheduled.is_none());

        // Verify post_channels are deleted
        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        let post_channels = get_post_channels(&app_pool, post_id, user_id).await?;
        assert!(post_channels.is_empty());

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_delete_post_wrong_user(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        // Setup
        let user1_id = "user_1";
        let user2_id = "user_2";
        let post_id = "post_1";
        db_fixtures::create_test_user(&pool, user1_id, "user1@example.com", "password").await?;
        db_fixtures::create_test_user(&pool, user2_id, "user2@example.com", "password").await?;
        db_fixtures::create_test_post(
            &pool,
            post_id,
            user1_id,
            Some("https://example.com/image.jpg"),
            "Test caption",
            vec![],
            None,
            "image",
            vec![],
            None,
        ).await?;

        // Try to delete as user2 (should fail)
        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        let result = delete_post(&app_pool, post_id, user2_id, None).await;
        assert!(result.is_err());

        // Verify post still exists
        let post = get_post(&app_pool, post_id, user1_id).await?;
        assert!(post.is_some());

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_list_draft_posts(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        // Setup
        let user_id = "user_1";
        let channel_id = "channel_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;
        db_fixtures::create_test_channel(
            &pool,
            channel_id,
            user_id,
            "Test Channel",
            "Instagram",
            Some("token"),
            Some("ig_user_id"),
        ).await?;
        
        // Create a draft post
        let now = db_fixtures::current_timestamp();
        let draft_post = Post {
            id: "post_draft_1".to_string(),
            user_id: user_id.to_string(),
            media_url: Some("https://example.com/draft.jpg".to_string()),
            caption: "Draft caption".to_string(),
            tags: vec!["draft".to_string()],
            location: None,
            media_type: "image".to_string(),
            status: crate::types::PostStatus::Draft,
            created_at: now,
            updated_at: now,
        };
        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        create_post(&app_pool, draft_post, vec![channel_id.to_string()], vec![], None).await?;
        
        // Create a scheduled post (should not be in draft list)
        let scheduled_post = Post {
            id: "post_scheduled_1".to_string(),
            user_id: user_id.to_string(),
            media_url: Some("https://example.com/scheduled.jpg".to_string()),
            caption: "Scheduled caption".to_string(),
            tags: vec![],
            location: None,
            media_type: "image".to_string(),
            status: crate::types::PostStatus::Scheduled,
            created_at: now,
            updated_at: now,
        };
        create_post(&app_pool, scheduled_post, vec![channel_id.to_string()], vec![], Some(now + 3600)).await?;

        // Test - list only drafts
        let drafts = list_draft_posts(&app_pool, user_id).await?;
        
        assert_eq!(drafts.len(), 1);
        assert_eq!(drafts[0].0.id, "post_draft_1");
        assert_eq!(drafts[0].0.status, crate::types::PostStatus::Draft);
        assert_eq!(drafts[0].0.caption, "Draft caption");

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_post_status_persistence(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        // Setup
        let user_id = "user_1";
        let channel_id = "channel_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;
        db_fixtures::create_test_channel(
            &pool,
            channel_id,
            user_id,
            "Test Channel",
            "Instagram",
            Some("token"),
            Some("ig_user_id"),
        ).await?;

        // Create draft post
        let now = db_fixtures::current_timestamp();
        let post = Post {
            id: "post_1".to_string(),
            user_id: user_id.to_string(),
            media_url: Some("https://example.com/image.jpg".to_string()),
            caption: "Test caption".to_string(),
            tags: vec![],
            location: None,
            media_type: "image".to_string(),
            status: crate::types::PostStatus::Draft,
            created_at: now,
            updated_at: now,
        };
        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        create_post(&app_pool, post, vec![channel_id.to_string()], vec![], None).await?;

        // Verify status is saved as draft
        let retrieved = get_post(&app_pool, "post_1", user_id).await?;
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().status, crate::types::PostStatus::Draft);

        // Update to scheduled
        let updated = Post {
            id: "post_1".to_string(),
            user_id: user_id.to_string(),
            media_url: Some("https://example.com/image.jpg".to_string()),
            caption: "Test caption".to_string(),
            tags: vec![],
            location: None,
            media_type: "image".to_string(),
            status: crate::types::PostStatus::Scheduled,
            created_at: now,
            updated_at: now + 1,
        };
        update_post(&app_pool, updated, vec![channel_id.to_string()], vec![], Some(now + 3600), user_id).await?;

        // Verify status changed to scheduled
        let retrieved = get_post(&app_pool, "post_1", user_id).await?;
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().status, crate::types::PostStatus::Scheduled);

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_draft_to_scheduled_conversion(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        // Setup
        let user_id = "user_1";
        let channel_id = "channel_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;
        db_fixtures::create_test_channel(
            &pool,
            channel_id,
            user_id,
            "Test Channel",
            "Instagram",
            Some("token"),
            Some("ig_user_id"),
        ).await?;

        // Create draft post
        let now = db_fixtures::current_timestamp();
        let draft_post = Post {
            id: "post_1".to_string(),
            user_id: user_id.to_string(),
            media_url: Some("https://example.com/image.jpg".to_string()),
            caption: "Draft post".to_string(),
            tags: vec![],
            location: None,
            media_type: "image".to_string(),
            status: crate::types::PostStatus::Draft,
            created_at: now,
            updated_at: now,
        };
        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        create_post(&app_pool, draft_post, vec![channel_id.to_string()], vec![], None).await?;

        // Verify it's a draft
        let drafts = list_draft_posts(&app_pool, user_id).await?;
        assert_eq!(drafts.len(), 1);

        // Convert to scheduled
        let schedule_time = now + 3600;
        let scheduled_post = Post {
            id: "post_1".to_string(),
            user_id: user_id.to_string(),
            media_url: Some("https://example.com/image.jpg".to_string()),
            caption: "Draft post".to_string(),
            tags: vec![],
            location: None,
            media_type: "image".to_string(),
            status: crate::types::PostStatus::Scheduled,
            created_at: now,
            updated_at: now + 1,
        };
        update_post(&app_pool, scheduled_post, vec![channel_id.to_string()], vec![], Some(schedule_time), user_id).await?;

        // Verify it's no longer in drafts
        let drafts_after = list_draft_posts(&app_pool, user_id).await?;
        assert_eq!(drafts_after.len(), 0);

        // Verify it's scheduled
        let retrieved = get_post(&app_pool, "post_1", user_id).await?;
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().status, crate::types::PostStatus::Scheduled);

        // Verify scheduled_posts entry exists
        let scheduled = sqlx::query("SELECT schedule_time FROM scheduled_posts WHERE post_id = ?")
            .bind("post_1")
            .fetch_optional(&pool)
            .await
            .context("Database error")?;
        assert!(scheduled.is_some());

        Ok(())
    }
}
