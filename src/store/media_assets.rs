use crate::types::MediaAsset;
use crate::db::AppPool;
use crate::utils::conversions::{u64_to_i64, option_u32_to_i64, option_u64_to_i64, i64_to_u64_or_zero, option_i64_to_u32, option_i64_to_u64};
use crate::utils::timestamp;
use anyhow::Error;
use sqlx::{Row, sqlite::Sqlite};
use serde_json;
use sha2::{Sha256, Digest};

/// Filter options for listing media assets
#[derive(Default)]
pub struct MediaAssetFilters {
    pub mime_type: Option<String>,
    pub tag: Option<String>,
    pub start_date: Option<i64>,
    pub end_date: Option<i64>,
}

/// Create a new media asset record
pub async fn create_media_asset(
    pool: &AppPool,
    asset: MediaAsset,
) -> Result<MediaAsset, Error> {
    let sqlite_pool = pool.inner();
    let tags_json = serde_json::to_string(&asset.tags)?;
    let created_at_i64 = u64_to_i64(asset.created_at);
    let updated_at_i64 = u64_to_i64(asset.updated_at);
    let file_size_i64 = u64_to_i64(asset.file_size);
    let width_i64 = option_u32_to_i64(asset.width);
    let height_i64 = option_u32_to_i64(asset.height);
    let duration_i64 = option_u32_to_i64(asset.duration);
    let deleted_at_i64 = option_u64_to_i64(asset.deleted_at);

    sqlx::query(
        r#"
        INSERT INTO media_assets 
        (id, user_id, filename, stored_filename, file_path, file_size, mime_type, width, height, duration, thumbnail_path, file_hash, tags, created_at, updated_at, deleted_at)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&asset.id)
    .bind(&asset.user_id)
    .bind(&asset.filename)
    .bind(&asset.stored_filename)
    .bind(&asset.file_path)
    .bind(file_size_i64)
    .bind(&asset.mime_type)
    .bind(width_i64)
    .bind(height_i64)
    .bind(duration_i64)
    .bind(&asset.thumbnail_path)
    .bind(&asset.file_hash)
    .bind(&tags_json)
    .bind(created_at_i64)
    .bind(updated_at_i64)
    .bind(deleted_at_i64)
    .execute(sqlite_pool)
    .await?;

    Ok(asset)
}

/// Get a media asset by ID (only non-deleted assets)
pub async fn get_media_asset(
    pool: &AppPool,
    id: &str,
    user_id: &str,
) -> Result<Option<MediaAsset>, Error> {
    let row = sqlx::query(
        r#"
        SELECT id, user_id, filename, stored_filename, file_path, file_size, mime_type, width, height, duration, thumbnail_path, file_hash, tags, created_at, updated_at, deleted_at
        FROM media_assets
        WHERE id = ? AND user_id = ? AND deleted_at IS NULL
        "#,
    )
    .bind(id)
    .bind(user_id)
    .fetch_optional(pool.inner())
    .await?;

    if let Some(row) = row {
        let tags_str: String = row.get(12);
        let tags: Vec<String> = serde_json::from_str(&tags_str).unwrap_or_default();
        Ok(Some(MediaAsset {
            id: row.get(0),
            user_id: row.get(1),
            filename: row.get(2),
            stored_filename: row.get(3),
            file_path: row.get(4),
            file_size: i64_to_u64_or_zero(row.get::<i64, _>(5)),
            mime_type: row.get(6),
            width: option_i64_to_u32(row.get::<Option<i64>, _>(7)),
            height: option_i64_to_u32(row.get::<Option<i64>, _>(8)),
            duration: option_i64_to_u32(row.get::<Option<i64>, _>(9)),
            thumbnail_path: row.get(10),
            file_hash: row.get(11),
            tags,
            created_at: i64_to_u64_or_zero(row.get::<i64, _>(13)),
            updated_at: i64_to_u64_or_zero(row.get::<i64, _>(14)),
            deleted_at: option_i64_to_u64(row.get::<Option<i64>, _>(15)),
        }))
    } else {
        Ok(None)
    }
}

/// List media assets for a user with optional filters
pub async fn list_media_assets(
    pool: &AppPool,
    user_id: &str,
    limit: Option<i64>,
    offset: Option<i64>,
    filters: Option<MediaAssetFilters>,
) -> Result<Vec<MediaAsset>, Error> {
    let limit = limit.unwrap_or(50);
    let offset = offset.unwrap_or(0);
    let filters = filters.unwrap_or_default();

    // Build query string dynamically
    let mut query_str = String::from(
        r#"
        SELECT id, user_id, filename, stored_filename, file_path, file_size, mime_type, width, height, duration, thumbnail_path, file_hash, tags, created_at, updated_at, deleted_at
        FROM media_assets
        WHERE user_id = ? AND deleted_at IS NULL
        "#,
    );

    // Add filters
    if filters.mime_type.is_some() {
        query_str.push_str(" AND mime_type = ?");
    }
    if filters.tag.is_some() {
        query_str.push_str(" AND tags LIKE ?");
    }
    if filters.start_date.is_some() {
        query_str.push_str(" AND created_at >= ?");
    }
    if filters.end_date.is_some() {
        query_str.push_str(" AND created_at <= ?");
    }

    query_str.push_str(" ORDER BY created_at DESC LIMIT ? OFFSET ?");

    // Build query with bindings
    let mut query = sqlx::query::<Sqlite>(&query_str).bind(user_id);

    if let Some(mt) = filters.mime_type.as_deref() {
        query = query.bind(mt);
    }
    if let Some(tag) = filters.tag.as_deref() {
        // Use LIKE to search for tag in JSON array
        let tag_pattern = format!("%\"{}\"%", tag);
        query = query.bind(tag_pattern);
    }
    if let Some(start) = filters.start_date {
        query = query.bind(start);
    }
    if let Some(end) = filters.end_date {
        query = query.bind(end);
    }
    query = query.bind(limit).bind(offset);

    let rows = query.fetch_all(pool.inner()).await?;

    // Convert rows to MediaAsset using column indices
    let mut assets = Vec::new();
    for row in rows {
        let tags_str: String = row.get(12); // tags column index
        let tags: Vec<String> = serde_json::from_str(&tags_str).unwrap_or_default();
        
        assets.push(MediaAsset {
            id: row.get(0),
            user_id: row.get(1),
            filename: row.get(2),
            stored_filename: row.get(3),
            file_path: row.get(4),
            file_size: i64_to_u64_or_zero(row.get::<i64, _>(5)),
            mime_type: row.get(6),
            width: option_i64_to_u32(row.get::<Option<i64>, _>(7)),
            height: option_i64_to_u32(row.get::<Option<i64>, _>(8)),
            duration: option_i64_to_u32(row.get::<Option<i64>, _>(9)),
            thumbnail_path: row.get(10),
            file_hash: row.get(11),
            tags,
            created_at: i64_to_u64_or_zero(row.get::<i64, _>(13)),
            updated_at: i64_to_u64_or_zero(row.get::<i64, _>(14)),
            deleted_at: option_i64_to_u64(row.get::<Option<i64>, _>(15)),
        });
    }

    Ok(assets)
}

/// Update a media asset (tags, metadata)
pub async fn update_media_asset(
    pool: &AppPool,
    id: &str,
    user_id: &str,
    tags: Option<Vec<String>>,
    thumbnail_path: Option<Option<String>>,
) -> Result<(), Error> {
    let now = timestamp::now_i64();

    // Use a simpler approach with separate queries
    if let Some(new_tags) = tags {
        let tags_json = serde_json::to_string(&new_tags)?;
        sqlx::query(
            "UPDATE media_assets SET tags = ?, updated_at = ? WHERE id = ? AND user_id = ? AND deleted_at IS NULL",
        )
        .bind(&tags_json)
        .bind(now)
        .bind(id)
        .bind(user_id)
        .execute(pool.inner())
        .await?;
    }

    if let Some(new_thumbnail_path) = thumbnail_path {
        sqlx::query(
            "UPDATE media_assets SET thumbnail_path = ?, updated_at = ? WHERE id = ? AND user_id = ? AND deleted_at IS NULL",
        )
        .bind(&new_thumbnail_path)
        .bind(now)
        .bind(id)
        .bind(user_id)
        .execute(pool.inner())
        .await?;
    }

    Ok(())
}

/// Soft delete a media asset
pub async fn delete_media_asset(
    pool: &AppPool,
    id: &str,
    user_id: &str,
) -> Result<(), Error> {
    let now = timestamp::now_i64();

    sqlx::query(
        "UPDATE media_assets SET deleted_at = ?, updated_at = ? WHERE id = ? AND user_id = ? AND deleted_at IS NULL",
    )
    .bind(now)
    .bind(now)
    .bind(id)
    .bind(user_id)
    .execute(pool.inner())
    .await?;

    Ok(())
}

/// Get media asset by stored filename
pub async fn get_media_by_filename(
    pool: &AppPool,
    stored_filename: &str,
    user_id: &str,
) -> Result<Option<MediaAsset>, Error> {
    let row = sqlx::query(
        r#"
        SELECT id, user_id, filename, stored_filename, file_path, file_size, mime_type, width, height, duration, thumbnail_path, file_hash, tags, created_at, updated_at, deleted_at
        FROM media_assets
        WHERE stored_filename = ? AND user_id = ? AND deleted_at IS NULL
        "#,
    )
    .bind(stored_filename)
    .bind(user_id)
    .fetch_optional(pool.inner())
    .await?;

    if let Some(row) = row {
        let tags_str: String = row.get(12);
        let tags: Vec<String> = serde_json::from_str(&tags_str).unwrap_or_default();
        Ok(Some(MediaAsset {
            id: row.get(0),
            user_id: row.get(1),
            filename: row.get(2),
            stored_filename: row.get(3),
            file_path: row.get(4),
            file_size: i64_to_u64_or_zero(row.get::<i64, _>(5)),
            mime_type: row.get(6),
            width: option_i64_to_u32(row.get::<Option<i64>, _>(7)),
            height: option_i64_to_u32(row.get::<Option<i64>, _>(8)),
            duration: option_i64_to_u32(row.get::<Option<i64>, _>(9)),
            thumbnail_path: row.get(10),
            file_hash: row.get(11),
            tags,
            created_at: i64_to_u64_or_zero(row.get::<i64, _>(13)),
            updated_at: i64_to_u64_or_zero(row.get::<i64, _>(14)),
            deleted_at: option_i64_to_u64(row.get::<Option<i64>, _>(15)),
        }))
    } else {
        Ok(None)
    }
}

/// Link a post to a media asset
pub async fn link_post_to_media_asset(
    pool: &AppPool,
    post_id: &str,
    media_asset_id: &str,
) -> Result<(), Error> {
    let now = timestamp::now_i64();

    sqlx::query(
        "INSERT OR IGNORE INTO post_media_assets (post_id, media_asset_id, created_at) VALUES (?, ?, ?)",
    )
    .bind(post_id)
    .bind(media_asset_id)
    .bind(now)
    .execute(pool.inner())
    .await?;

    Ok(())
}

/// Get media assets linked to a post
pub async fn get_media_assets_for_post(
    pool: &AppPool,
    post_id: &str,
) -> Result<Vec<MediaAsset>, Error> {
    let rows = sqlx::query(
        r#"
        SELECT m.id, m.user_id, m.filename, m.stored_filename, m.file_path, m.file_size, m.mime_type, m.width, m.height, m.duration, m.thumbnail_path, m.file_hash, m.tags, m.created_at, m.updated_at, m.deleted_at
        FROM media_assets m
        INNER JOIN post_media_assets pma ON m.id = pma.media_asset_id
        WHERE pma.post_id = ? AND m.deleted_at IS NULL
        ORDER BY pma.created_at ASC
        "#,
    )
    .bind(post_id)
    .fetch_all(pool.inner())
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| {
            let tags_str: String = row.get(12);
            let tags: Vec<String> = serde_json::from_str(&tags_str).unwrap_or_default();
            MediaAsset {
                id: row.get(0),
                user_id: row.get(1),
                filename: row.get(2),
                stored_filename: row.get(3),
                file_path: row.get(4),
                file_size: i64_to_u64_or_zero(row.get::<i64, _>(5)),
                mime_type: row.get(6),
                width: option_i64_to_u32(row.get::<Option<i64>, _>(7)),
                height: option_i64_to_u32(row.get::<Option<i64>, _>(8)),
                duration: option_i64_to_u32(row.get::<Option<i64>, _>(9)),
                thumbnail_path: row.get(10),
                file_hash: row.get(11),
                tags,
                created_at: i64_to_u64_or_zero(row.get::<i64, _>(13)),
                updated_at: i64_to_u64_or_zero(row.get::<i64, _>(14)),
                deleted_at: option_i64_to_u64(row.get::<Option<i64>, _>(15)),
            }
        })
        .collect())
}

/// Get reference count for a media asset (how many posts use it)
pub async fn get_media_asset_reference_count(
    pool: &AppPool,
    media_asset_id: &str,
) -> Result<i64, Error> {
    let row = sqlx::query(
        "SELECT COUNT(*) as count FROM post_media_assets WHERE media_asset_id = ?",
    )
    .bind(media_asset_id)
    .fetch_one(pool.inner())
    .await?;

    Ok(row.get::<i64, _>(0))
}

/// Find media asset by file hash (for duplicate detection)
pub async fn get_media_by_hash(
    pool: &AppPool,
    file_hash: &str,
    user_id: &str,
) -> Result<Option<MediaAsset>, Error> {
    let row = sqlx::query(
        r#"
        SELECT id, user_id, filename, stored_filename, file_path, file_size, mime_type, width, height, duration, thumbnail_path, file_hash, tags, created_at, updated_at, deleted_at
        FROM media_assets
        WHERE file_hash = ? AND user_id = ? AND deleted_at IS NULL
        LIMIT 1
        "#,
    )
    .bind(file_hash)
    .bind(user_id)
    .fetch_optional(pool.inner())
    .await?;

    if let Some(row) = row {
        let tags_str: String = row.get(12);
        let tags: Vec<String> = serde_json::from_str(&tags_str).unwrap_or_default();
        Ok(Some(MediaAsset {
            id: row.get(0),
            user_id: row.get(1),
            filename: row.get(2),
            stored_filename: row.get(3),
            file_path: row.get(4),
            file_size: i64_to_u64_or_zero(row.get::<i64, _>(5)),
            mime_type: row.get(6),
            width: option_i64_to_u32(row.get::<Option<i64>, _>(7)),
            height: option_i64_to_u32(row.get::<Option<i64>, _>(8)),
            duration: option_i64_to_u32(row.get::<Option<i64>, _>(9)),
            thumbnail_path: row.get(10),
            file_hash: row.get(11),
            tags,
            created_at: i64_to_u64_or_zero(row.get::<i64, _>(13)),
            updated_at: i64_to_u64_or_zero(row.get::<i64, _>(14)),
            deleted_at: option_i64_to_u64(row.get::<Option<i64>, _>(15)),
        }))
    } else {
        Ok(None)
    }
}

/// Calculate SHA256 hash of file data
pub fn calculate_file_hash(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::SqlitePool;
    use crate::test_utils::db_fixtures;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[sqlx::test(migrations = "./migrations")]
    async fn test_create_media_asset(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;

        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let asset = MediaAsset {
            id: "asset_1".to_string(),
            user_id: user_id.to_string(),
            filename: "test.jpg".to_string(),
            stored_filename: "1234567890_test.jpg".to_string(),
            file_path: "/static/uploads/1234567890_test.jpg".to_string(),
            file_size: 1024,
            mime_type: "image/jpeg".to_string(),
            width: Some(1920),
            height: Some(1080),
            duration: None,
            thumbnail_path: Some("/static/uploads/thumb_1234567890_test.jpg".to_string()),
            file_hash: None,
            tags: vec!["test".to_string(), "image".to_string()],
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };

        let result = create_media_asset(&app_pool, asset.clone()).await?;
        assert_eq!(result.id, "asset_1");
        assert_eq!(result.user_id, user_id);
        assert_eq!(result.filename, "test.jpg");
        assert_eq!(result.tags.len(), 2);

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_media_asset(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;

        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let asset = MediaAsset {
            id: "asset_1".to_string(),
            user_id: user_id.to_string(),
            filename: "test.jpg".to_string(),
            stored_filename: "1234567890_test.jpg".to_string(),
            file_path: "/static/uploads/1234567890_test.jpg".to_string(),
            file_size: 1024,
            mime_type: "image/jpeg".to_string(),
            width: Some(1920),
            height: Some(1080),
            duration: None,
            thumbnail_path: None,
            file_hash: None,
            tags: vec![],
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };

        create_media_asset(&app_pool, asset).await?;

        let result = get_media_asset(&app_pool, "asset_1", user_id).await?;
        assert!(result.is_some());
        let retrieved = result.unwrap();
        assert_eq!(retrieved.id, "asset_1");
        assert_eq!(retrieved.filename, "test.jpg");

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_media_asset_not_found(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;

        let app_pool = crate::db::AppPool::from_sqlite(pool);
        let result = get_media_asset(&app_pool, "nonexistent", user_id).await?;
        assert!(result.is_none());

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_media_asset_wrong_user(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        let user1_id = "user_1";
        let user2_id = "user_2";
        db_fixtures::create_test_user(&pool, user1_id, "user1@example.com", "password").await?;
        db_fixtures::create_test_user(&pool, user2_id, "user2@example.com", "password").await?;

        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let asset = MediaAsset {
            id: "asset_1".to_string(),
            user_id: user1_id.to_string(),
            filename: "test.jpg".to_string(),
            stored_filename: "1234567890_test.jpg".to_string(),
            file_path: "/static/uploads/1234567890_test.jpg".to_string(),
            file_size: 1024,
            mime_type: "image/jpeg".to_string(),
            width: None,
            height: None,
            duration: None,
            thumbnail_path: None,
            file_hash: None,
            tags: vec![],
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };

        create_media_asset(&app_pool, asset).await?;

        let result = get_media_asset(&app_pool, "asset_1", user2_id).await?;
        assert!(result.is_none());

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_list_media_assets(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;

        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // Create multiple assets
        for i in 1..=3 {
            let asset = MediaAsset {
                id: format!("asset_{}", i),
                user_id: user_id.to_string(),
                filename: format!("test_{}.jpg", i),
                stored_filename: format!("1234567890_test_{}.jpg", i),
                file_path: format!("/static/uploads/1234567890_test_{}.jpg", i),
                file_size: 1024 * i as u64,
                mime_type: "image/jpeg".to_string(),
                width: None,
                height: None,
            duration: None,
            thumbnail_path: None,
            file_hash: None,
            tags: vec![],
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
            create_media_asset(&app_pool, asset).await?;
        }

        let result = list_media_assets(&app_pool, user_id, None, None, None).await?;
        assert_eq!(result.len(), 3);

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_list_media_assets_with_filters(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;

        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // Create assets with different mime types
        let asset1 = MediaAsset {
            id: "asset_1".to_string(),
            user_id: user_id.to_string(),
            filename: "test.jpg".to_string(),
            stored_filename: "1234567890_test.jpg".to_string(),
            file_path: "/static/uploads/1234567890_test.jpg".to_string(),
            file_size: 1024,
            mime_type: "image/jpeg".to_string(),
            width: None,
            height: None,
            duration: None,
            thumbnail_path: None,
            file_hash: None,
            tags: vec!["photo".to_string()],
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
        create_media_asset(&app_pool, asset1).await?;

        let asset2 = MediaAsset {
            id: "asset_2".to_string(),
            user_id: user_id.to_string(),
            filename: "test.mp4".to_string(),
            stored_filename: "1234567890_test.mp4".to_string(),
            file_path: "/static/uploads/1234567890_test.mp4".to_string(),
            file_size: 2048,
            mime_type: "video/mp4".to_string(),
            width: None,
            height: None,
            duration: Some(60),
            thumbnail_path: None,
            file_hash: None,
            tags: vec!["video".to_string()],
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
        create_media_asset(&app_pool, asset2).await?;

        // Filter by mime type
        let filters = MediaAssetFilters {
            mime_type: Some("image/jpeg".to_string()),
            ..Default::default()
        };
        let result = list_media_assets(&app_pool, user_id, None, None, Some(filters)).await?;
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].mime_type, "image/jpeg");

        // Filter by tag
        let filters = MediaAssetFilters {
            tag: Some("photo".to_string()),
            ..Default::default()
        };
        let result = list_media_assets(&app_pool, user_id, None, None, Some(filters)).await?;
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].tags[0], "photo");

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_update_media_asset(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;

        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let asset = MediaAsset {
            id: "asset_1".to_string(),
            user_id: user_id.to_string(),
            filename: "test.jpg".to_string(),
            stored_filename: "1234567890_test.jpg".to_string(),
            file_path: "/static/uploads/1234567890_test.jpg".to_string(),
            file_size: 1024,
            mime_type: "image/jpeg".to_string(),
            width: None,
            height: None,
            duration: None,
            thumbnail_path: None,
            file_hash: None,
            tags: vec!["old".to_string()],
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };

        create_media_asset(&app_pool, asset).await?;

        // Update tags
        update_media_asset(&app_pool, "asset_1", user_id, Some(vec!["new".to_string(), "tag".to_string()]), None).await?;

        let updated = get_media_asset(&app_pool, "asset_1", user_id).await?.unwrap();
        assert_eq!(updated.tags, vec!["new", "tag"]);

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_delete_media_asset(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;

        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let asset = MediaAsset {
            id: "asset_1".to_string(),
            user_id: user_id.to_string(),
            filename: "test.jpg".to_string(),
            stored_filename: "1234567890_test.jpg".to_string(),
            file_path: "/static/uploads/1234567890_test.jpg".to_string(),
            file_size: 1024,
            mime_type: "image/jpeg".to_string(),
            width: None,
            height: None,
            duration: None,
            thumbnail_path: None,
            file_hash: None,
            tags: vec![],
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };

        create_media_asset(&app_pool, asset).await?;

        // Soft delete
        delete_media_asset(&app_pool, "asset_1", user_id).await?;

        // Should not be retrievable
        let result = get_media_asset(&app_pool, "asset_1", user_id).await?;
        assert!(result.is_none());

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_media_by_filename(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;

        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let stored_filename = "1234567890_test.jpg";
        let asset = MediaAsset {
            id: "asset_1".to_string(),
            user_id: user_id.to_string(),
            filename: "test.jpg".to_string(),
            stored_filename: stored_filename.to_string(),
            file_path: "/static/uploads/1234567890_test.jpg".to_string(),
            file_size: 1024,
            mime_type: "image/jpeg".to_string(),
            width: None,
            height: None,
            duration: None,
            thumbnail_path: None,
            file_hash: None,
            tags: vec![],
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };

        create_media_asset(&app_pool, asset).await?;

        let result = get_media_by_filename(&app_pool, stored_filename, user_id).await?;
        assert!(result.is_some());
        assert_eq!(result.unwrap().stored_filename, stored_filename);

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_link_post_to_media_asset(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // Create asset
        let app_pool = crate::db::AppPool::from_sqlite(pool.clone());
        let asset = MediaAsset {
            id: "asset_1".to_string(),
            user_id: user_id.to_string(),
            filename: "test.jpg".to_string(),
            stored_filename: "1234567890_test.jpg".to_string(),
            file_path: "/static/uploads/1234567890_test.jpg".to_string(),
            file_size: 1024,
            mime_type: "image/jpeg".to_string(),
            width: None,
            height: None,
            duration: None,
            thumbnail_path: None,
            file_hash: None,
            tags: vec![],
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
        create_media_asset(&app_pool, asset).await?;

        // Create post
        db_fixtures::create_test_post(
            &pool,
            "post_1",
            user_id,
            Some("/static/uploads/1234567890_test.jpg"),
            "Test caption",
            vec![],
            None,
            "image",
            vec![],
            None,
        ).await?;

        // Link post to asset
        let app_pool = crate::db::AppPool::from_sqlite(pool);
        link_post_to_media_asset(&app_pool, "post_1", "asset_1").await?;

        // Get assets for post
        let assets = get_media_assets_for_post(&app_pool, "post_1").await?;
        assert_eq!(assets.len(), 1);
        assert_eq!(assets[0].id, "asset_1");

        // Check reference count
        let count = get_media_asset_reference_count(&app_pool, "asset_1").await?;
        assert_eq!(count, 1);

        Ok(())
    }
}

