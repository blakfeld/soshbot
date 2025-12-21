use crate::types::PostTemplate;
use crate::utils::conversions::{u64_to_i64, i64_to_u64_or_zero};
use crate::utils::timestamp;
use crate::http::error::AppError;
use sqlx::SqlitePool;
use sqlx::Row;
use serde_json;

/// Create a new post template
pub async fn create_template(
    pool: &SqlitePool,
    template: PostTemplate,
) -> Result<PostTemplate, AppError> {
    let tags_json = serde_json::to_string(&template.tags)?;
    let default_channels_json = serde_json::to_string(&template.default_channels)?;
    let created_at_i64 = u64_to_i64(template.created_at);
    let updated_at_i64 = u64_to_i64(template.updated_at);

    let platform_captions_json = serde_json::to_string(&template.platform_captions)?;
    
    sqlx::query(
        r#"
        INSERT INTO post_templates 
        (id, user_id, name, description, caption, platform_captions, tags, location, default_channels, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&template.id)
    .bind(&template.user_id)
    .bind(&template.name)
    .bind(&template.description)
    .bind(&template.caption)
    .bind(&platform_captions_json)
    .bind(&tags_json)
    .bind(&template.location)
    .bind(&default_channels_json)
    .bind(created_at_i64)
    .bind(updated_at_i64)
    .execute(pool)
    .await?;

    Ok(template)
}

/// Get a post template by ID (with ownership check)
pub async fn get_template(
    pool: &SqlitePool,
    id: &str,
    user_id: &str,
) -> Result<Option<PostTemplate>, AppError> {
    // We keep the manual mapping here because tags and default_channels are stored as JSON strings
    // and PostTemplate expects Vec<String>. `FromRow` is less helpful for this specific table.
    let row = sqlx::query(
        r#"
        SELECT id, user_id, name, description, caption, platform_captions, tags, location, default_channels, created_at, updated_at
        FROM post_templates
        WHERE id = ? AND user_id = ?
        "#,
    )
    .bind(id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;

    if let Some(row) = row {
        let tags_json: String = row.try_get("tags")?;
        let default_channels_json: String = row.try_get("default_channels")?;
        let platform_captions_json: String = row.try_get("platform_captions")?;
        let tags: Vec<String> = serde_json::from_str(&tags_json).unwrap_or_default();
        let default_channels: Vec<String> =
            serde_json::from_str(&default_channels_json).unwrap_or_default();
        let platform_captions: std::collections::HashMap<String, String> =
            serde_json::from_str(&platform_captions_json).unwrap_or_default();

        Ok(Some(PostTemplate {
            id: row.try_get("id")?,
            user_id: row.try_get("user_id")?,
            name: row.try_get("name")?,
            description: row.try_get("description")?,
            caption: row.try_get("caption")?,
            platform_captions,
            tags,
            location: row.try_get("location")?,
            default_channels,
            created_at: i64_to_u64_or_zero(row.try_get::<i64, _>("created_at")?),
            updated_at: i64_to_u64_or_zero(row.try_get::<i64, _>("updated_at")?),
        }))
    } else {
        Ok(None)
    }
}

/// List post templates for a user
pub async fn list_templates(
    pool: &SqlitePool,
    user_id: &str,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<Vec<PostTemplate>, AppError> {
    let limit = limit.unwrap_or(50);
    let offset = offset.unwrap_or(0);

    let rows = sqlx::query(
        r#"
        SELECT id, user_id, name, description, caption, platform_captions, tags, location, default_channels, created_at, updated_at
        FROM post_templates
        WHERE user_id = ?
        ORDER BY created_at DESC
        LIMIT ? OFFSET ?
        "#,
    )
    .bind(user_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    let templates = rows
        .into_iter()
        .map(|row| {
            let tags_json: String = row.try_get("tags")?;
            let default_channels_json: String = row.try_get("default_channels")?;
            let platform_captions_json: String = row.try_get("platform_captions")?;
            let tags: Vec<String> = serde_json::from_str(&tags_json).unwrap_or_default();
            let default_channels: Vec<String> =
                serde_json::from_str(&default_channels_json).unwrap_or_default();
            let platform_captions: std::collections::HashMap<String, String> =
                serde_json::from_str(&platform_captions_json).unwrap_or_default();

            Ok::<_, AppError>(PostTemplate {
                id: row.try_get("id")?,
                user_id: row.try_get("user_id")?,
                name: row.try_get("name")?,
                description: row.try_get("description")?,
                caption: row.try_get("caption")?,
                platform_captions,
                tags,
                location: row.try_get("location")?,
                default_channels,
                created_at: i64_to_u64_or_zero(row.try_get::<i64, _>("created_at")?),
                updated_at: i64_to_u64_or_zero(row.try_get::<i64, _>("updated_at")?),
            })
        })
        .collect::<Result<Vec<_>, _>>()?;

    Ok(templates)
}

/// Update a post template
#[allow(clippy::too_many_arguments)]
pub async fn update_template(
    pool: &SqlitePool,
    id: &str,
    user_id: &str,
    name: Option<String>,
    description: Option<Option<String>>,
    caption: Option<String>,
    platform_captions: Option<std::collections::HashMap<String, String>>,
    tags: Option<Vec<String>>,
    location: Option<Option<String>>,
    default_channels: Option<Vec<String>>,
) -> Result<(), AppError> {
    let now = timestamp::now_i64();

    // Build update query dynamically based on what fields are provided
    let mut updates = Vec::new();

    if name.is_some() {
        updates.push("name = ?");
    }
    if description.is_some() {
        updates.push("description = ?");
    }
    if caption.is_some() {
        updates.push("caption = ?");
    }
    if platform_captions.is_some() {
        updates.push("platform_captions = ?");
    }
    if tags.is_some() {
        updates.push("tags = ?");
    }
    if location.is_some() {
        updates.push("location = ?");
    }
    if default_channels.is_some() {
        updates.push("default_channels = ?");
    }

    if updates.is_empty() {
        return Ok(()); // Nothing to update
    }

    updates.push("updated_at = ?");

    let update_str = updates.join(", ");
    let query_str = format!(
        "UPDATE post_templates SET {} WHERE id = ? AND user_id = ?",
        update_str
    );

    let mut query_builder = sqlx::query::<sqlx::Sqlite>(&query_str);

    if let Some(ref new_name) = name {
        query_builder = query_builder.bind(new_name);
    }
    if let Some(ref desc) = description {
        query_builder = query_builder.bind(desc);
    }
    if let Some(ref new_caption) = caption {
        query_builder = query_builder.bind(new_caption);
    }
    if let Some(ref platform_caps) = platform_captions {
        let platform_captions_json = serde_json::to_string(platform_caps)?;
        query_builder = query_builder.bind(platform_captions_json);
    }
    if let Some(ref new_tags) = tags {
        let tags_json = serde_json::to_string(new_tags)?;
        // Move the String into the query so its lifetime is tied to the query itself
        query_builder = query_builder.bind(tags_json);
    }
    if let Some(ref loc) = location {
        query_builder = query_builder.bind(loc);
    }
    if let Some(ref channels) = default_channels {
        let channels_json = serde_json::to_string(channels)?;
        // Same as above: bind the owned String to avoid lifetime issues
        query_builder = query_builder.bind(channels_json);
    }

    query_builder = query_builder.bind(now).bind(id).bind(user_id);

    query_builder.execute(pool).await?;

    Ok(())
}

/// Delete a post template
pub async fn delete_template(
    pool: &SqlitePool,
    id: &str,
    user_id: &str,
) -> Result<(), AppError> {
    sqlx::query(
        "DELETE FROM post_templates WHERE id = ? AND user_id = ?",
    )
    .bind(id)
    .bind(user_id)
    .execute(pool)
    .await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::SqlitePool;
    use crate::test_utils::db_fixtures;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[sqlx::test(migrations = "./migrations")]
    async fn test_create_template(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let mut platform_captions = std::collections::HashMap::new();
        platform_captions.insert("X".to_string(), "Short X version".to_string());
        
        let template = PostTemplate {
            id: "template_1".to_string(),
            user_id: user_id.to_string(),
            name: "Test Template".to_string(),
            description: Some("A test template".to_string()),
            caption: "Check out {{location}} on {{date}}!".to_string(),
            platform_captions,
            tags: vec!["test".to_string(), "template".to_string()],
            location: Some("New York".to_string()),
            default_channels: vec!["channel_1".to_string()],
            created_at: now,
            updated_at: now,
        };

        let result = create_template(&pool, template.clone()).await;
        assert!(result.is_ok());

        let retrieved = get_template(&pool, "template_1", "user_1").await.unwrap();
        assert!(retrieved.is_some());
        let retrieved = retrieved.unwrap();
        assert_eq!(retrieved.name, template.name);
        assert_eq!(retrieved.caption, template.caption);
        assert_eq!(retrieved.tags, template.tags);
        
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_list_templates(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // Create test user
        db_fixtures::create_test_user(&pool, "user_1", "test@example.com", "password").await?;

        // Create multiple templates
        for i in 1..=3 {
            let template = PostTemplate {
                id: format!("template_{}", i),
                user_id: "user_1".to_string(),
                name: format!("Template {}", i),
                description: None,
                caption: "Test caption".to_string(),
                platform_captions: std::collections::HashMap::new(),
                tags: vec![],
                location: None,
                default_channels: vec![],
                created_at: now,
                updated_at: now,
            };
            create_template(&pool, template).await?;
        }

        let templates = list_templates(&pool, "user_1", None, None).await?;
        assert_eq!(templates.len(), 3);
        
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_update_template(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        db_fixtures::create_test_user(&pool, "user_1", "test@example.com", "password").await?;

        let template = PostTemplate {
            id: "template_1".to_string(),
            user_id: "user_1".to_string(),
            name: "Original Name".to_string(),
            description: None,
            caption: "Original caption".to_string(),
            platform_captions: std::collections::HashMap::new(),
            tags: vec![],
            location: None,
            default_channels: vec![],
            created_at: now,
            updated_at: now,
        };

        create_template(&pool, template).await?;

        update_template(
            &pool,
            "template_1",
            "user_1",
            Some("Updated Name".to_string()),
            None,
            Some("Updated caption".to_string()),
            None,
            None,
            None,
            None,
        )
        .await?;

        let updated = get_template(&pool, "template_1", "user_1").await?.unwrap();
        assert_eq!(updated.name, "Updated Name");
        assert_eq!(updated.caption, "Updated caption");
        
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_delete_template(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        db_fixtures::create_test_user(&pool, "user_1", "test@example.com", "password").await?;

        let template = PostTemplate {
            id: "template_1".to_string(),
            user_id: "user_1".to_string(),
            name: "Test Template".to_string(),
            description: None,
            caption: "Test caption".to_string(),
            platform_captions: std::collections::HashMap::new(),
            tags: vec![],
            location: None,
            default_channels: vec![],
            created_at: now,
            updated_at: now,
        };

        create_template(&pool, template).await?;

        delete_template(&pool, "template_1", "user_1").await?;

        let deleted = get_template(&pool, "template_1", "user_1").await?;
        assert!(deleted.is_none());
        
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_template_ownership(pool: SqlitePool) -> anyhow::Result<()> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        db_fixtures::create_test_user(&pool, "user_1", "test1@example.com", "password").await?;
        db_fixtures::create_test_user(&pool, "user_2", "test2@example.com", "password").await?;

        let template = PostTemplate {
            id: "template_1".to_string(),
            user_id: "user_1".to_string(),
            name: "User 1 Template".to_string(),
            description: None,
            caption: "Test caption".to_string(),
            platform_captions: std::collections::HashMap::new(),
            tags: vec![],
            location: None,
            default_channels: vec![],
            created_at: now,
            updated_at: now,
        };

        create_template(&pool, template).await?;

        // User 2 cannot access user 1's template
        let result = get_template(&pool, "template_1", "user_2").await?;
        assert!(result.is_none());

        // User 2 cannot delete user 1's template
        let result = delete_template(&pool, "template_1", "user_2").await;
        // Should not error, but also should not delete anything
        assert!(result.is_ok());
        
        // Verify template still exists for user 1
        let exists = get_template(&pool, "template_1", "user_1").await?;
        assert!(exists.is_some());
        
        Ok(())
    }
}

