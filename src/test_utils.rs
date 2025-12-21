// Test utilities for unit tests
// This module is only compiled when running tests

#[cfg(test)]
pub mod db_fixtures {
    use sqlx::SqlitePool;
    use std::time::{SystemTime, UNIX_EPOCH};
    use bcrypt;
    use serde_json;

    /// Clean up test database (optional, since sqlx::test creates isolated databases)
    pub async fn cleanup_test_db(pool: &SqlitePool) {
        // Clean up tables for tests that need a fresh state
        sqlx::query("DELETE FROM post_channels").execute(pool).await.ok();
        sqlx::query("DELETE FROM scheduled_posts").execute(pool).await.ok();
        sqlx::query("DELETE FROM posts").execute(pool).await.ok();
        sqlx::query("DELETE FROM channel_configs").execute(pool).await.ok();
        sqlx::query("DELETE FROM channels").execute(pool).await.ok();
        sqlx::query("DELETE FROM users").execute(pool).await.ok();
    }

    /// Create a test user in the database
    pub async fn create_test_user(
        pool: &SqlitePool,
        user_id: &str,
        email: &str,
        password: &str,
    ) -> anyhow::Result<()> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        let hashed_password = bcrypt::hash(password, bcrypt::DEFAULT_COST)
            .expect("Failed to hash password");
        
        let name = "Test User";
        let created_at = now as i64;
        let updated_at = now as i64;
        sqlx::query("INSERT INTO users (id, name, email, password, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)")
            .bind(user_id)
            .bind(name)
            .bind(email)
            .bind(hashed_password)
            .bind(created_at)
            .bind(updated_at)
            .execute(pool)
            .await
            .map_err(|e| anyhow::anyhow!("Failed to create test user: {}", e))?;
        
        Ok(())
    }

    /// Create a test channel in the database
    pub async fn create_test_channel(
        pool: &SqlitePool,
        channel_id: &str,
        user_id: &str,
        name: &str,
        channel_type: &str,
        access_token: Option<&str>,
        user_ig_id: Option<&str>,
    ) -> anyhow::Result<()> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        // Insert channel
        let created_at = now as i64;
        let updated_at = now as i64;
        sqlx::query(
            "INSERT INTO channels (id, user_id, name, channel_type, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(channel_id)
        .bind(user_id)
        .bind(name)
        .bind(channel_type)
        .bind(created_at)
        .bind(updated_at)
        .execute(pool)
        .await
        .map_err(|e| anyhow::anyhow!("Failed to create test channel: {}", e))?;
        
        // Insert channel config if provided
        if let (Some(token), Some(ig_id)) = (access_token, user_ig_id) {
            let created_at = now as i64;
            let updated_at = now as i64;
            sqlx::query(
                "INSERT INTO channel_configs (channel_id, access_token, user_id, created_at, updated_at) VALUES (?, ?, ?, ?, ?)",
            )
            .bind(channel_id)
            .bind(token)
            .bind(ig_id)
            .bind(created_at)
            .bind(updated_at)
            .execute(pool)
            .await
            .map_err(|e| anyhow::anyhow!("Failed to create channel config: {}", e))?;
        }
        
        Ok(())
    }

    /// Create a test post in the database
    #[allow(clippy::too_many_arguments)]
    pub async fn create_test_post(
        pool: &SqlitePool,
        post_id: &str,
        user_id: &str,
        media_url: Option<&str>,
        caption: &str,
        tags: Vec<String>,
        location: Option<&str>,
        media_type: &str,
        channel_ids: Vec<String>,
        schedule_time: Option<u64>,
    ) -> anyhow::Result<()> {
        let mut tx = pool.begin().await?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        let tags_json = serde_json::to_string(&tags).unwrap();
        
        // Insert post
        let created_at = now as i64;
        let updated_at = now as i64;
        // Determine status: 'scheduled' if schedule_time is provided, otherwise 'draft'
        let status = if schedule_time.is_some() { "scheduled" } else { "draft" };
        sqlx::query(
            "INSERT INTO posts (id, user_id, media_url, caption, tags, location, media_type, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(post_id)
        .bind(user_id)
        .bind(media_url)
        .bind(caption)
        .bind(tags_json)
        .bind(location)
        .bind(media_type)
        .bind(status)
        .bind(created_at)
        .bind(updated_at)
        .execute(&mut *tx)
        .await
        .map_err(|e| anyhow::anyhow!("Failed to insert post: {}", e))?;
        
        // Insert post_channels
        let empty_json = "{}";
        let created_at = now as i64;
        let updated_at = now as i64;
        for channel_id in &channel_ids {
            sqlx::query(
                "INSERT INTO post_channels (post_id, channel_id, channel_specific_data, created_at, updated_at) VALUES (?, ?, ?, ?, ?)",
            )
            .bind(post_id)
            .bind(channel_id)
            .bind(empty_json)
            .bind(created_at)
            .bind(updated_at)
            .execute(&mut *tx)
            .await
            .map_err(|e| anyhow::anyhow!("Failed to insert post_channel: {}", e))?;
        }
        
        // Insert scheduled_post if schedule_time is provided
        if let Some(sched_time) = schedule_time {
            let scheduled_id = format!("{}_scheduled", post_id);
            let schedule_time_i64 = sched_time as i64;
            let created_at = now as i64;
            let updated_at = now as i64;
            sqlx::query(
                "INSERT INTO scheduled_posts (id, post_id, schedule_time, created_at, updated_at) VALUES (?, ?, ?, ?, ?)",
            )
            .bind(&scheduled_id)
            .bind(post_id)
            .bind(schedule_time_i64)
            .bind(created_at)
            .bind(updated_at)
            .execute(&mut *tx)
            .await
            .map_err(|e| anyhow::anyhow!("Failed to insert scheduled_post: {}", e))?;
        }
        
        tx.commit().await
            .map_err(|e| anyhow::anyhow!("Failed to commit transaction: {}", e))?;
        Ok(())
    }

    /// Get current timestamp in seconds
    pub fn current_timestamp() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }
}

