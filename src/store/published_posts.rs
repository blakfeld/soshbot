use crate::db::AppPool;
use anyhow::Error;
use sqlx::Row;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

/// Filter options for listing published posts
#[derive(Default)]
pub struct PublishedPostFilters {
    pub channel_id: Option<String>,
    pub status: Option<String>,
    pub start_date: Option<i64>,
    pub end_date: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PublishedPost {
    pub id: String,
    pub post_id: String,
    pub channel_id: String,
    pub user_id: String,
    pub published_at: u64,
    pub ig_media_id: Option<String>,
    pub status: String, // 'success', 'failed', 'partial'
    pub error_message: Option<String>,
    pub retry_count: i64,
    pub last_retry_at: Option<u64>,
    pub next_retry_at: Option<u64>,
    pub max_retries: i64,
    pub created_at: u64,
    pub updated_at: u64,
}

#[derive(Debug, Serialize)]
pub struct PublishedPostStats {
    pub total_published: i64,
    pub successful: i64,
    pub failed: i64,
    pub today: i64,
    pub this_week: i64,
    pub this_month: i64,
}

/// Record a published post (success or failure)
/// When status is "failed" and no_retry is true, the failure won't be retried by the scheduler.
#[allow(clippy::too_many_arguments)]
pub async fn record_published_post(
    pool: &AppPool,
    post_id: &str,
    channel_id: &str,
    user_id: &str,
    ig_media_id: Option<&str>,
    status: &str,
    error_message: Option<&str>,
    no_retry: bool,
) -> Result<PublishedPost, Error> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap();

    let now_secs = now.as_secs();
    let now_nanos = now.subsec_nanos();
    let max_retries = 3;
    let retry_count = if no_retry { max_retries } else { 0 };

    // Include nanoseconds to avoid UNIQUE constraint collision when recording same failure multiple times per second
    let id = format!("pub_{}_{}_{}_{:09}", post_id, channel_id, now_secs, now_nanos);
    let published_at = now_secs;
    let created_at = now_secs;
    let updated_at = now_secs;

    let created_at_i64 = created_at as i64;
    let updated_at_i64 = updated_at as i64;
    let published_at_i64 = published_at as i64;

    sqlx::query(
        r#"
        INSERT INTO published_posts 
        (id, post_id, channel_id, user_id, published_at, ig_media_id, status, error_message, retry_count, max_retries, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(post_id)
    .bind(channel_id)
    .bind(user_id)
    .bind(published_at_i64)
    .bind(ig_media_id)
    .bind(status)
    .bind(error_message)
    .bind(retry_count)
    .bind(max_retries)
    .bind(created_at_i64)
    .bind(updated_at_i64)
    .execute(pool.inner())
    .await?;

    Ok(PublishedPost {
        id,
        post_id: post_id.to_string(),
        channel_id: channel_id.to_string(),
        user_id: user_id.to_string(),
        published_at,
        ig_media_id: ig_media_id.map(|s| s.to_string()),
        status: status.to_string(),
        error_message: error_message.map(|s| s.to_string()),
        retry_count,
        last_retry_at: None,
        next_retry_at: None,
        max_retries,
        created_at,
        updated_at,
    })
}

/// List published posts for a user with optional filters
pub async fn list_published_posts(
    pool: &AppPool,
    user_id: &str,
    limit: Option<i64>,
    offset: Option<i64>,
    filters: Option<PublishedPostFilters>,
) -> Result<Vec<PublishedPost>, Error> {
    let limit = limit.unwrap_or(50);
    let offset = offset.unwrap_or(0);
    let filters = filters.unwrap_or_default();
    
    // Build query string dynamically
    let mut query_str = String::from(
        r#"
        SELECT id, post_id, channel_id, user_id, published_at, ig_media_id, status, error_message, retry_count, last_retry_at, next_retry_at, max_retries, created_at, updated_at
        FROM published_posts
        WHERE user_id = ?
        "#
    );
    
    // Add filters
    if filters.channel_id.is_some() {
        query_str.push_str(" AND channel_id = ?");
    }
    if filters.status.is_some() {
        query_str.push_str(" AND status = ?");
    }
    if filters.start_date.is_some() {
        query_str.push_str(" AND published_at >= ?");
    }
    if filters.end_date.is_some() {
        query_str.push_str(" AND published_at <= ?");
    }
    
    query_str.push_str(" ORDER BY published_at DESC LIMIT ? OFFSET ?");
    
    // Build query with bindings - SQLite uses ? for all parameters and binds in order
    let mut query = sqlx::query(&query_str).bind(user_id);
    
    if let Some(ch_id) = filters.channel_id.as_deref() {
        query = query.bind(ch_id);
    }
    if let Some(st) = filters.status.as_deref() {
        query = query.bind(st);
    }
    if let Some(start) = filters.start_date {
        query = query.bind(start);
    }
    if let Some(end) = filters.end_date {
        query = query.bind(end);
    }
    query = query.bind(limit).bind(offset);
    
    let rows = query.fetch_all(pool.inner()).await?;
    
    Ok(rows
        .into_iter()
        .map(|row| PublishedPost {
            id: row.try_get::<String, _>(0).unwrap_or_default(),
            post_id: row.try_get(1).unwrap_or_default(),
            channel_id: row.try_get(2).unwrap_or_default(),
            user_id: row.try_get(3).unwrap_or_default(),
            published_at: row.try_get::<i64, _>(4).unwrap_or(0) as u64,
            ig_media_id: row.try_get::<Option<String>, _>(5).ok().flatten(),
            status: row.try_get(6).unwrap_or_default(),
            error_message: row.try_get::<Option<String>, _>(7).ok().flatten(),
            retry_count: row.try_get(8).unwrap_or(0),
            last_retry_at: row.try_get::<Option<i64>, _>(9).ok().flatten().map(|t| t as u64),
            next_retry_at: row.try_get::<Option<i64>, _>(10).ok().flatten().map(|t| t as u64),
            max_retries: row.try_get(11).unwrap_or(3),
            created_at: row.try_get::<i64, _>(12).unwrap_or(0) as u64,
            updated_at: row.try_get::<i64, _>(13).unwrap_or(0) as u64,
        })
        .collect())
}

/// Get statistics about published posts for a user
pub async fn get_published_post_stats(
    pool: &AppPool,
    user_id: &str,
) -> Result<PublishedPostStats, Error> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    
    // Get start of day, week, and month
    use chrono::{DateTime, Utc, TimeZone, Datelike};
    let now_dt: DateTime<Utc> = Utc.timestamp_opt(now, 0).unwrap();
    
    let start_of_day = now_dt.date_naive().and_hms_opt(0, 0, 0).unwrap();
    let start_of_day_ts = start_of_day.and_utc().timestamp();
    
    let days_since_monday = now_dt.weekday().num_days_from_monday() as i64;
    let start_of_week = start_of_day_ts - (days_since_monday * 86400);
    
    let start_of_month = now_dt.date_naive().with_day(1).unwrap().and_hms_opt(0, 0, 0).unwrap();
    let start_of_month_ts = start_of_month.and_utc().timestamp();
    
    // Get total counts
    let total_row = sqlx::query("SELECT COUNT(*) as count FROM published_posts WHERE user_id = ?")
        .bind(user_id)
        .fetch_one(pool.inner())
        .await?;
    let total: i64 = total_row.try_get("count")?;
    
    let successful_row = sqlx::query(
        "SELECT COUNT(*) as count FROM published_posts WHERE user_id = ? AND status = 'success'",
    )
    .bind(user_id)
    .fetch_one(pool.inner())
    .await?;
    let successful: i64 = successful_row.try_get("count")?;
    
    let failed_row = sqlx::query(
        "SELECT COUNT(*) as count FROM published_posts WHERE user_id = ? AND status = 'failed'",
    )
    .bind(user_id)
    .fetch_one(pool.inner())
    .await?;
    let failed: i64 = failed_row.try_get("count")?;
    
    let today_row = sqlx::query(
        "SELECT COUNT(*) as count FROM published_posts WHERE user_id = ? AND published_at >= ?",
    )
    .bind(user_id)
    .bind(start_of_day_ts)
    .fetch_one(pool.inner())
    .await?;
    let today: i64 = today_row.try_get("count")?;
    
    let this_week_row = sqlx::query(
        "SELECT COUNT(*) as count FROM published_posts WHERE user_id = ? AND published_at >= ?",
    )
    .bind(user_id)
    .bind(start_of_week)
    .fetch_one(pool.inner())
    .await?;
    let this_week: i64 = this_week_row.try_get("count")?;
    
    let this_month_row = sqlx::query(
        "SELECT COUNT(*) as count FROM published_posts WHERE user_id = ? AND published_at >= ?",
    )
    .bind(user_id)
    .bind(start_of_month_ts)
    .fetch_one(pool.inner())
    .await?;
    let this_month: i64 = this_month_row.try_get("count")?;
    
    Ok(PublishedPostStats {
        total_published: total,
        successful,
        failed,
        today,
        this_week,
        this_month,
    })
}

/// Get a single published post by ID
pub async fn get_published_post(
    pool: &AppPool,
    id: &str,
    user_id: &str,
) -> Result<Option<PublishedPost>, Error> {
    let row = sqlx::query(
        r#"
        SELECT id, post_id, channel_id, user_id, published_at, ig_media_id, status, error_message, retry_count, last_retry_at, next_retry_at, max_retries, created_at, updated_at
        FROM published_posts
        WHERE id = ? AND user_id = ?
        "#,
    )
    .bind(id)
    .bind(user_id)
    .fetch_optional(pool.inner())
    .await?;
    
    if let Some(r) = row {
        Ok(Some(PublishedPost {
            id: r.try_get("id")?,
            post_id: r.try_get("post_id")?,
            channel_id: r.try_get("channel_id")?,
            user_id: r.try_get("user_id")?,
            published_at: r.try_get::<i64, _>("published_at")? as u64,
            ig_media_id: r.try_get::<Option<String>, _>("ig_media_id")?,
            status: r.try_get("status")?,
            error_message: r.try_get::<Option<String>, _>("error_message")?,
            retry_count: r.try_get::<i64, _>("retry_count")?,
            last_retry_at: r.try_get::<Option<i64>, _>("last_retry_at")?.map(|t| t as u64),
            next_retry_at: r.try_get::<Option<i64>, _>("next_retry_at")?.map(|t| t as u64),
            max_retries: r.try_get::<i64, _>("max_retries")?,
            created_at: r.try_get::<i64, _>("created_at")? as u64,
            updated_at: r.try_get::<i64, _>("updated_at")? as u64,
        }))
    } else {
        Ok(None)
    }
}

/// Get failed posts that are ready for retry
pub async fn get_failed_posts_for_retry(
    pool: &AppPool,
) -> Result<Vec<PublishedPost>, Error> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    
    let rows = sqlx::query(
        r#"
        SELECT id, post_id, channel_id, user_id, published_at, ig_media_id, status, error_message, retry_count, last_retry_at, next_retry_at, max_retries, created_at, updated_at
        FROM published_posts
        WHERE status = 'failed'
          AND retry_count < max_retries
          AND (next_retry_at IS NULL OR next_retry_at <= ?)
        ORDER BY next_retry_at ASC NULLS FIRST, published_at ASC
        "#,
    )
    .bind(now)
    .fetch_all(pool.inner())
    .await?;
    
    rows
        .into_iter()
        .map(|r| {
            Ok::<_, Error>(PublishedPost {
                id: r.try_get("id")?,
                post_id: r.try_get("post_id")?,
                channel_id: r.try_get("channel_id")?,
                user_id: r.try_get("user_id")?,
                published_at: r.try_get::<i64, _>("published_at")? as u64,
                ig_media_id: r.try_get::<Option<String>, _>("ig_media_id")?,
                status: r.try_get("status")?,
                error_message: r.try_get::<Option<String>, _>("error_message")?,
                retry_count: r.try_get::<i64, _>("retry_count")?,
                last_retry_at: r.try_get::<Option<i64>, _>("last_retry_at")?.map(|t| t as u64),
                next_retry_at: r.try_get::<Option<i64>, _>("next_retry_at")?.map(|t| t as u64),
                max_retries: r.try_get::<i64, _>("max_retries")?,
                created_at: r.try_get::<i64, _>("created_at")? as u64,
                updated_at: r.try_get::<i64, _>("updated_at")? as u64,
            })
        })
        .collect::<Result<Vec<_>, _>>()
}

/// Update retry information for a failed post
pub async fn update_retry_info(
    pool: &AppPool,
    id: &str,
    retry_count: i64,
    last_retry_at: Option<u64>,
    next_retry_at: Option<u64>,
) -> Result<(), Error> {
    let updated_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    
    let last_retry_at_i64 = last_retry_at.map(|t| t as i64);
    let next_retry_at_i64 = next_retry_at.map(|t| t as i64);
    
    sqlx::query(
        r#"
        UPDATE published_posts
        SET retry_count = ?, last_retry_at = ?, next_retry_at = ?, updated_at = ?
        WHERE id = ?
        "#,
    )
    .bind(retry_count)
    .bind(last_retry_at_i64)
    .bind(next_retry_at_i64)
    .bind(updated_at)
    .bind(id)
    .execute(pool.inner())
    .await?;
    
    Ok(())
}

/// Get all failed published posts for a specific post
pub async fn get_failed_posts_for_post(
    pool: &AppPool,
    post_id: &str,
    user_id: &str,
) -> Result<Vec<PublishedPost>, Error> {
    let rows = sqlx::query(
        r#"
        SELECT id, post_id, channel_id, user_id, published_at, ig_media_id, status, error_message, retry_count, last_retry_at, next_retry_at, max_retries, created_at, updated_at
        FROM published_posts
        WHERE post_id = ? AND user_id = ? AND status = 'failed'
        ORDER BY published_at DESC
        "#,
    )
    .bind(post_id)
    .bind(user_id)
    .fetch_all(pool.inner())
    .await?;
    
    rows
        .into_iter()
        .map(|r| {
            Ok::<_, Error>(PublishedPost {
                id: r.try_get("id")?,
                post_id: r.try_get("post_id")?,
                channel_id: r.try_get("channel_id")?,
                user_id: r.try_get("user_id")?,
                published_at: r.try_get::<i64, _>("published_at")? as u64,
                ig_media_id: r.try_get::<Option<String>, _>("ig_media_id")?,
                status: r.try_get("status")?,
                error_message: r.try_get::<Option<String>, _>("error_message")?,
                retry_count: r.try_get::<i64, _>("retry_count")?,
                last_retry_at: r.try_get::<Option<i64>, _>("last_retry_at")?.map(|t| t as u64),
                next_retry_at: r.try_get::<Option<i64>, _>("next_retry_at")?.map(|t| t as u64),
                max_retries: r.try_get::<i64, _>("max_retries")?,
                created_at: r.try_get::<i64, _>("created_at")? as u64,
                updated_at: r.try_get::<i64, _>("updated_at")? as u64,
            })
        })
        .collect::<Result<Vec<_>, _>>()
}



#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::SqlitePool;
    use crate::test_utils::db_fixtures;
    use crate::db::AppPool;

    #[sqlx::test(migrations = "./migrations")]
    async fn test_record_published_post_success(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;
        db_fixtures::create_test_channel(&pool, "channel_1", user_id, "Channel 1", "Instagram", Some("token"), Some("ig_id")).await?;
        db_fixtures::create_test_post(&pool, "post_1", user_id, None, "Test post", vec![], None, "image", vec!["channel_1".to_string()], None).await?;

        let app_pool = AppPool::from_sqlite(pool);
        let result = record_published_post(
            &app_pool,
            "post_1",
            "channel_1",
            user_id,
            Some("ig_media_123"),
            "success",
            None,
            false,
        ).await?;

        assert_eq!(result.post_id, "post_1");
        assert_eq!(result.channel_id, "channel_1");
        assert_eq!(result.status, "success");
        assert_eq!(result.ig_media_id, Some("ig_media_123".to_string()));
        assert_eq!(result.retry_count, 0);

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_record_published_post_failed(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;
        db_fixtures::create_test_channel(&pool, "channel_1", user_id, "Channel 1", "Instagram", Some("token"), Some("ig_id")).await?;
        db_fixtures::create_test_post(&pool, "post_1", user_id, None, "Test post", vec![], None, "image", vec!["channel_1".to_string()], None).await?;

        let app_pool = AppPool::from_sqlite(pool);
        let result = record_published_post(
            &app_pool,
            "post_1",
            "channel_1",
            user_id,
            None,
            "failed",
            Some("Network error"),
            false,
        ).await?;

        assert_eq!(result.status, "failed");
        assert_eq!(result.error_message, Some("Network error".to_string()));

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_list_published_posts(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;
        db_fixtures::create_test_channel(&pool, "channel_1", user_id, "Channel 1", "Instagram", Some("token"), Some("ig_id")).await?;
        db_fixtures::create_test_channel(&pool, "channel_2", user_id, "Channel 2", "Instagram", Some("token2"), Some("ig_id2")).await?;
        db_fixtures::create_test_post(&pool, "post_1", user_id, None, "Test post 1", vec![], None, "image", vec!["channel_1".to_string()], None).await?;
        db_fixtures::create_test_post(&pool, "post_2", user_id, None, "Test post 2", vec![], None, "image", vec!["channel_1".to_string()], None).await?;
        db_fixtures::create_test_post(&pool, "post_3", user_id, None, "Test post 3", vec![], None, "image", vec!["channel_2".to_string()], None).await?;

        let app_pool = AppPool::from_sqlite(pool.clone());
        
        record_published_post(&app_pool, "post_1", "channel_1", user_id, None, "success", None, false).await?;
        record_published_post(&app_pool, "post_2", "channel_1", user_id, None, "success", None, false).await?;
        record_published_post(&app_pool, "post_3", "channel_2", user_id, None, "failed", Some("Error"), false).await?;

        let result = list_published_posts(&app_pool, user_id, None, None, None).await?;

        assert_eq!(result.len(), 3);
        assert!(result.iter().any(|p| p.post_id == "post_1"));
        assert!(result.iter().any(|p| p.post_id == "post_2"));
        assert!(result.iter().any(|p| p.post_id == "post_3"));

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_list_published_posts_with_filters(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;
        db_fixtures::create_test_channel(&pool, "channel_1", user_id, "Channel 1", "Instagram", Some("token"), Some("ig_id")).await?;
        db_fixtures::create_test_channel(&pool, "channel_2", user_id, "Channel 2", "Instagram", Some("token2"), Some("ig_id2")).await?;
        db_fixtures::create_test_post(&pool, "post_1", user_id, None, "Test post 1", vec![], None, "image", vec!["channel_1".to_string()], None).await?;
        db_fixtures::create_test_post(&pool, "post_2", user_id, None, "Test post 2", vec![], None, "image", vec!["channel_1".to_string()], None).await?;
        db_fixtures::create_test_post(&pool, "post_3", user_id, None, "Test post 3", vec![], None, "image", vec!["channel_2".to_string()], None).await?;

        let app_pool = AppPool::from_sqlite(pool.clone());
        
        record_published_post(&app_pool, "post_1", "channel_1", user_id, None, "success", None, false).await?;
        record_published_post(&app_pool, "post_2", "channel_1", user_id, None, "failed", Some("Error"), false).await?;
        record_published_post(&app_pool, "post_3", "channel_2", user_id, None, "success", None, false).await?;

        // Filter by status
        let filters = PublishedPostFilters {
            status: Some("success".to_string()),
            ..Default::default()
        };
        let result = list_published_posts(&app_pool, user_id, None, None, Some(filters)).await?;

        assert_eq!(result.len(), 2);
        assert!(result.iter().all(|p| p.status == "success"));

        // Filter by channel
        let filters = PublishedPostFilters {
            channel_id: Some("channel_1".to_string()),
            ..Default::default()
        };
        let result = list_published_posts(&app_pool, user_id, None, None, Some(filters)).await?;

        assert_eq!(result.len(), 2);
        assert!(result.iter().all(|p| p.channel_id == "channel_1"));

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_published_post(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;
        db_fixtures::create_test_channel(&pool, "channel_1", user_id, "Channel 1", "Instagram", Some("token"), Some("ig_id")).await?;
        db_fixtures::create_test_post(&pool, "post_1", user_id, None, "Test post", vec![], None, "image", vec!["channel_1".to_string()], None).await?;

        let app_pool = AppPool::from_sqlite(pool.clone());
        let published = record_published_post(&app_pool, "post_1", "channel_1", user_id, None, "success", None, false).await?;

        let result = get_published_post(&app_pool, &published.id, user_id).await?;

        assert!(result.is_some());
        let post = result.unwrap();
        assert_eq!(post.id, published.id);
        assert_eq!(post.post_id, "post_1");

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_published_post_not_found(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;

        let app_pool = AppPool::from_sqlite(pool);
        let result = get_published_post(&app_pool, "nonexistent", user_id).await?;

        assert!(result.is_none());

        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn test_get_published_post_stats(pool: SqlitePool) -> anyhow::Result<()> {
        db_fixtures::cleanup_test_db(&pool).await;

        let user_id = "user_1";
        db_fixtures::create_test_user(&pool, user_id, "test@example.com", "password").await?;
        db_fixtures::create_test_channel(&pool, "channel_1", user_id, "Channel 1", "Instagram", Some("token"), Some("ig_id")).await?;
        db_fixtures::create_test_post(&pool, "post_1", user_id, None, "Test post 1", vec![], None, "image", vec!["channel_1".to_string()], None).await?;
        db_fixtures::create_test_post(&pool, "post_2", user_id, None, "Test post 2", vec![], None, "image", vec!["channel_1".to_string()], None).await?;
        db_fixtures::create_test_post(&pool, "post_3", user_id, None, "Test post 3", vec![], None, "image", vec!["channel_1".to_string()], None).await?;

        let app_pool = AppPool::from_sqlite(pool.clone());
        
        record_published_post(&app_pool, "post_1", "channel_1", user_id, None, "success", None, false).await?;
        record_published_post(&app_pool, "post_2", "channel_1", user_id, None, "success", None, false).await?;
        record_published_post(&app_pool, "post_3", "channel_1", user_id, None, "failed", Some("Error"), false).await?;

        let stats = get_published_post_stats(&app_pool, user_id).await?;

        assert_eq!(stats.total_published, 3);
        assert_eq!(stats.successful, 2);
        assert_eq!(stats.failed, 1);

        Ok(())
    }
}
