use crate::types::Channel;
use crate::db::AppPool;
use anyhow::Error;

pub async fn list_channels(pool: &AppPool, user_id: &str) -> Result<Vec<Channel>, Error> {
    let sqlite_pool = pool.inner();
    let rows = sqlx::query!(
        "SELECT id, user_id, name, channel_type, created_at, updated_at FROM channels WHERE user_id = ? ORDER BY name",
        user_id
    )
    .fetch_all(sqlite_pool)
    .await?;

    let mut channels = Vec::new();
    for row in rows {
        let channel_type = match row.channel_type.as_str() {
            "Instagram" => crate::types::ChannelType::Instagram,
            _ => crate::types::ChannelType::Instagram, // Default
        };
        
        channels.push(Channel {
            id: row.id.unwrap_or_default(),
            user_id: row.user_id,
            name: row.name,
            channel_type,
            created_at: row.created_at as u64,
            updated_at: row.updated_at as u64,
        });
    }

    Ok(channels)
}

pub async fn get_channel(pool: &AppPool, id: &str, user_id: &str) -> Result<Option<Channel>, Error> {
    let sqlite_pool = pool.inner();
    let row = sqlx::query!(
        "SELECT id, user_id, name, channel_type, created_at, updated_at FROM channels WHERE id = ? AND user_id = ?",
        id, user_id
    )
    .fetch_optional(sqlite_pool)
    .await?;

    if let Some(row) = row {
        let channel_type = match row.channel_type.as_str() {
            "Instagram" => crate::types::ChannelType::Instagram,
            _ => crate::types::ChannelType::Instagram,
        };
        
        Ok(Some(Channel {
            id: row.id.unwrap_or_default(),
            user_id: row.user_id,
            name: row.name,
            channel_type,
            created_at: row.created_at as u64,
            updated_at: row.updated_at as u64,
        }))
    } else {
        Ok(None)
    }
}

pub async fn create_channel(
    pool: &AppPool,
    channel: Channel,
    access_token: String,
    user_ig_id: String,
) -> Result<Channel, Error> {
    let mut tx = pool.begin().await?;

    // Insert channel
    let created_at_i64 = channel.created_at as i64;
    let updated_at_i64 = channel.updated_at as i64;
    let channel_type_str = match channel.channel_type {
        crate::types::ChannelType::Instagram => "Instagram",
    };
    
    sqlx::query!(
        "INSERT INTO channels (id, user_id, name, channel_type, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)",
        channel.id, channel.user_id, channel.name, channel_type_str, created_at_i64, updated_at_i64
    )
    .execute(&mut *tx)
    .await?;

    // Insert channel config
    sqlx::query!(
        "INSERT INTO channel_configs (channel_id, access_token, user_id, created_at, updated_at) VALUES (?, ?, ?, ?, ?)",
        channel.id, access_token, user_ig_id, created_at_i64, updated_at_i64
    )
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(channel)
}

pub async fn update_channel(
    pool: &AppPool,
    channel: Channel,
    access_token: Option<String>,
    user_ig_id: Option<String>,
    user_id: &str,
) -> Result<Channel, Error> {
    let mut tx = pool.begin().await?;

    // Verify channel belongs to user
    let existing = sqlx::query!(
        "SELECT id FROM channels WHERE id = ? AND user_id = ?",
        channel.id, user_id
    )
    .fetch_optional(&mut *tx)
    .await?;

    if existing.is_none() {
        return Err(anyhow::anyhow!("Channel not found or access denied"));
    }

    // Update channel
    let updated_at_i64 = channel.updated_at as i64;
    let channel_type_str = match channel.channel_type {
        crate::types::ChannelType::Instagram => "Instagram",
    };
    
    sqlx::query!(
        "UPDATE channels SET name = ?, channel_type = ?, updated_at = ? WHERE id = ? AND user_id = ?",
        channel.name, channel_type_str, updated_at_i64, channel.id, user_id
    )
    .execute(&mut *tx)
    .await?;

    // Update channel config if provided
    if let (Some(token), Some(ig_id)) = (access_token, user_ig_id) {
        sqlx::query!(
            "UPDATE channel_configs SET access_token = ?, user_id = ?, updated_at = ? WHERE channel_id = ?",
            token, ig_id, updated_at_i64, channel.id
        )
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok(channel)
}

pub async fn delete_channel(pool: &AppPool, channel_id: &str, user_id: &str) -> Result<(), Error> {
    let sqlite_pool = pool.inner();
    // Channel configs and post_channels will be deleted via CASCADE
    sqlx::query!("DELETE FROM channels WHERE id = ? AND user_id = ?", channel_id, user_id)
        .execute(sqlite_pool)
        .await?;
    Ok(())
}

pub async fn get_channel_config(
    pool: &AppPool,
    channel_id: &str,
    user_id: &str,
) -> Result<Option<(String, String)>, Error> {
    let sqlite_pool = pool.inner();
    let row = sqlx::query!(
        r#"
        SELECT cc.access_token, cc.user_id 
        FROM channel_configs cc
        INNER JOIN channels c ON cc.channel_id = c.id
        WHERE cc.channel_id = ? AND c.user_id = ?
        "#,
        channel_id, user_id
    )
    .fetch_optional(sqlite_pool)
    .await?;

    if let Some(row) = row {
        Ok(Some((row.access_token, row.user_id)))
    } else {
        Ok(None)
    }
}

/// Verify that all channel IDs belong to the specified user
pub async fn verify_channel_ownership(
    pool: &AppPool,
    channel_ids: &[String],
    user_id: &str,
) -> Result<(), Error> {
    if channel_ids.is_empty() {
        return Ok(());
    }

    let sqlite_pool = pool.inner();
    // Verify each channel belongs to the user
    for channel_id in channel_ids {
        let exists = sqlx::query!(
            "SELECT id FROM channels WHERE id = ? AND user_id = ?",
            channel_id,
            user_id
        )
        .fetch_optional(sqlite_pool)
        .await?;

        if exists.is_none() {
            return Err(anyhow::anyhow!(
                "Channel {} does not belong to the user",
                channel_id
            ));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::SqlitePool;
    use anyhow::Context;
    use crate::test_utils::db_fixtures;
    use crate::types::{Channel, ChannelType};
    use crate::db::AppPool;

    #[sqlx::test(migrations = "./migrations")]
    async fn test_list_channels(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        // Setup
        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await
            .context("Database operation failed")?;
        db_fixtures::create_test_channel(
            &pool,
            "channel_1",
            user_id,
            "Channel 1",
            "Instagram",
            Some("token1"),
            Some("ig_user_id1"),
        ).await.context("Database operation failed")?;
        db_fixtures::create_test_channel(
            &pool,
            "channel_2",
            user_id,
            "Channel 2",
            "Instagram",
            Some("token2"),
            Some("ig_user_id2"),
        ).await.context("Database operation failed")?;

        // Test
        let app_pool = AppPool::from_sqlite(pool);
        let result = list_channels(&app_pool, user_id).await.context("Database operation failed")?;
        
        assert_eq!(result.len(), 2);
        assert!(result.iter().any(|c| c.name == "Channel 1"));
        assert!(result.iter().any(|c| c.name == "Channel 2"));

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_list_channels_empty(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await
            .context("Database operation failed")?;

        let app_pool = AppPool::from_sqlite(pool);
        let result = list_channels(&app_pool, user_id).await.context("Database operation failed")?;
        assert_eq!(result.len(), 0);

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_channel(pool: SqlitePool) -> anyhow::Result<()> {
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

        // Test
        let app_pool = AppPool::from_sqlite(pool);
        let result = get_channel(&app_pool, channel_id, user_id).await.context("Database operation failed")?;
        
        assert!(result.is_some());
        let channel = result.unwrap();
        assert_eq!(channel.id, channel_id);
        assert_eq!(channel.name, "Test Channel");
        assert!(matches!(channel.channel_type, ChannelType::Instagram));

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_channel_not_found(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await
            .context("Database operation failed")?;

        let app_pool = AppPool::from_sqlite(pool);
        let result = get_channel(&app_pool, "nonexistent", user_id).await.context("Database operation failed")?;
        assert!(result.is_none());

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_channel_wrong_user(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        // Setup
        let user1_id = "user_1";
        let user2_id = "user_2";
        let channel_id = "channel_1";
        db_fixtures::create_test_user(&pool, user1_id, "user1@example.com", "password").await
            .context("Database operation failed")?;
        db_fixtures::create_test_user(&pool, user2_id, "user2@example.com", "password").await
            .context("Database operation failed")?;
        db_fixtures::create_test_channel(
            &pool,
            channel_id,
            user1_id,
            "Test Channel",
            "Instagram",
            Some("token"),
            Some("ig_user_id"),
        ).await.context("Database operation failed")?;

        // Test - user2 should not see user1's channel
        let app_pool = AppPool::from_sqlite(pool);
        let result = get_channel(&app_pool, channel_id, user2_id).await.context("Database operation failed")?;
        assert!(result.is_none());

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_create_channel(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        // Setup
        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await
            .context("Database operation failed")?;

        let now = db_fixtures::current_timestamp();
        let channel = Channel {
            id: "channel_1".to_string(),
            user_id: user_id.to_string(),
            name: "Test Channel".to_string(),
            channel_type: ChannelType::Instagram,
            created_at: now,
            updated_at: now,
        };

        // Test
        let app_pool = AppPool::from_sqlite(pool);
        let result = create_channel(
            &app_pool,
            channel,
            "access_token".to_string(),
            "ig_user_id".to_string(),
        ).await;

        assert!(result.is_ok());
        let created = result.unwrap();
        assert_eq!(created.id, "channel_1");

        // Verify in database
        let db_channel = get_channel(&app_pool, "channel_1", user_id).await.context("Database operation failed")?;
        assert!(db_channel.is_some());

        // Verify channel config was created
        let config = get_channel_config(&app_pool, "channel_1", user_id).await.context("Database operation failed")?;
        assert!(config.is_some());
        let (token, ig_id) = config.unwrap();
        assert_eq!(token, "access_token");
        assert_eq!(ig_id, "ig_user_id");

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_update_channel(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        // Setup
        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await
            .context("Database operation failed")?;
        db_fixtures::create_test_channel(
            &pool,
            "channel_1",
            user_id,
            "Old Name",
            "Instagram",
            Some("old_token"),
            Some("old_ig_id"),
        ).await.context("Database operation failed")?;

        let now = db_fixtures::current_timestamp();
        let updated_channel = Channel {
            id: "channel_1".to_string(),
            user_id: user_id.to_string(),
            name: "New Name".to_string(),
            channel_type: ChannelType::Instagram,
            created_at: now - 3600, // Keep original
            updated_at: now,
        };

        // Test
        let app_pool = AppPool::from_sqlite(pool);
        let result = update_channel(
            &app_pool,
            updated_channel,
            Some("new_token".to_string()),
            Some("new_ig_id".to_string()),
            user_id,
        ).await;

        assert!(result.is_ok());

        // Verify update
        let db_channel = get_channel(&app_pool, "channel_1", user_id).await.context("Database operation failed")?;
        assert!(db_channel.is_some());
        assert_eq!(db_channel.unwrap().name, "New Name");

        // Verify config was updated
        let config = get_channel_config(&app_pool, "channel_1", user_id).await.context("Database operation failed")?;
        assert!(config.is_some());
        let (token, ig_id) = config.unwrap();
        assert_eq!(token, "new_token");
        assert_eq!(ig_id, "new_ig_id");

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_delete_channel(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        // Setup
        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await
            .context("Database operation failed")?;
        db_fixtures::create_test_channel(
            &pool,
            "channel_1",
            user_id,
            "Test Channel",
            "Instagram",
            Some("token"),
            Some("ig_user_id"),
        ).await.context("Database operation failed")?;

        // Test
        let app_pool = AppPool::from_sqlite(pool);
        let result = delete_channel(&app_pool, "channel_1", user_id).await;
        assert!(result.is_ok());

        // Verify deletion
        let db_channel = get_channel(&app_pool, "channel_1", user_id).await.context("Database operation failed")?;
        assert!(db_channel.is_none());

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_channel_config(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        // Setup
        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await
            .context("Database operation failed")?;
        db_fixtures::create_test_channel(
            &pool,
            "channel_1",
            user_id,
            "Test Channel",
            "Instagram",
            Some("test_token"),
            Some("test_ig_id"),
        ).await.context("Database operation failed")?;

        // Test
        let app_pool = AppPool::from_sqlite(pool);
        let result = get_channel_config(&app_pool, "channel_1", user_id).await.context("Database operation failed")?;
        
        assert!(result.is_some());
        let (token, ig_id) = result.unwrap();
        assert_eq!(token, "test_token");
        assert_eq!(ig_id, "test_ig_id");

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_verify_channel_ownership(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        // Setup
        let user1_id = "user_1";
        let user2_id = "user_2";
        db_fixtures::create_test_user(&pool, user1_id, "user1@example.com", "password").await
            .context("Database operation failed")?;
        db_fixtures::create_test_user(&pool, user2_id, "user2@example.com", "password").await
            .context("Database operation failed")?;
        db_fixtures::create_test_channel(
            &pool,
            "channel_1",
            user1_id,
            "Channel 1",
            "Instagram",
            Some("token"),
            Some("ig_user_id"),
        ).await.context("Database operation failed")?;
        db_fixtures::create_test_channel(
            &pool,
            "channel_2",
            user2_id,
            "Channel 2",
            "Instagram",
            Some("token"),
            Some("ig_user_id"),
        ).await.context("Database operation failed")?;

        // Test - user1 owns channel_1
        let app_pool = AppPool::from_sqlite(pool);
        let result = verify_channel_ownership(
            &app_pool,
            &["channel_1".to_string()],
            user1_id,
        ).await;
        assert!(result.is_ok());

        // Test - user1 does not own channel_2
        let result = verify_channel_ownership(
            &app_pool,
            &["channel_2".to_string()],
            user1_id,
        ).await;
        assert!(result.is_err());

        // Test - empty list should succeed
        let result = verify_channel_ownership(&app_pool, &[], user1_id).await;
        assert!(result.is_ok());

        Ok(())
    }
}

