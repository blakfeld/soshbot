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
pub async fn record_published_post(
    pool: &AppPool,
    post_id: &str,
    channel_id: &str,
    user_id: &str,
    ig_media_id: Option<&str>,
    status: &str,
    error_message: Option<&str>,
) -> Result<PublishedPost, Error> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    
    let id = format!("pub_{}_{}_{}", post_id, channel_id, now);
    let published_at = now;
    let created_at = now;
    let updated_at = now;
    
    let created_at_i64 = created_at as i64;
    let updated_at_i64 = updated_at as i64;
    let published_at_i64 = published_at as i64;
    
    sqlx::query!(
        r#"
        INSERT INTO published_posts 
        (id, post_id, channel_id, user_id, published_at, ig_media_id, status, error_message, retry_count, max_retries, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, 0, 3, ?, ?)
        "#,
        id,
        post_id,
        channel_id,
        user_id,
        published_at_i64,
        ig_media_id,
        status,
        error_message,
        created_at_i64,
        updated_at_i64
    )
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
        retry_count: 0,
        last_retry_at: None,
        next_retry_at: None,
        max_retries: 3,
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
        WHERE user_id = ?1
        "#
    );
    
    // Add filters
    if filters.channel_id.is_some() {
        query_str.push_str(" AND channel_id = ?2");
    }
    if filters.status.is_some() {
        query_str.push_str(" AND status = ?3");
    }
    if filters.start_date.is_some() {
        query_str.push_str(" AND published_at >= ?4");
    }
    if filters.end_date.is_some() {
        query_str.push_str(" AND published_at <= ?5");
    }
    
    query_str.push_str(" ORDER BY published_at DESC LIMIT ? OFFSET ?");
    
    // Build query with bindings - use positional parameters for SQLite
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
    let total = sqlx::query!(
        "SELECT COUNT(*) as count FROM published_posts WHERE user_id = ?",
        user_id
    )
    .fetch_one(pool.inner())
    .await?;
    
    let successful = sqlx::query!(
        "SELECT COUNT(*) as count FROM published_posts WHERE user_id = ? AND status = 'success'",
        user_id
    )
    .fetch_one(pool.inner())
    .await?;
    
    let failed = sqlx::query!(
        "SELECT COUNT(*) as count FROM published_posts WHERE user_id = ? AND status = 'failed'",
        user_id
    )
    .fetch_one(pool.inner())
    .await?;
    
    let today = sqlx::query!(
        "SELECT COUNT(*) as count FROM published_posts WHERE user_id = ? AND published_at >= ?",
        user_id, start_of_day_ts
    )
    .fetch_one(pool.inner())
    .await?;
    
    let this_week = sqlx::query!(
        "SELECT COUNT(*) as count FROM published_posts WHERE user_id = ? AND published_at >= ?",
        user_id, start_of_week
    )
    .fetch_one(pool.inner())
    .await?;
    
    let this_month = sqlx::query!(
        "SELECT COUNT(*) as count FROM published_posts WHERE user_id = ? AND published_at >= ?",
        user_id, start_of_month_ts
    )
    .fetch_one(pool.inner())
    .await?;
    
    Ok(PublishedPostStats {
        total_published: total.count,
        successful: successful.count,
        failed: failed.count,
        today: today.count,
        this_week: this_week.count,
        this_month: this_month.count,
    })
}

/// Get a single published post by ID
pub async fn get_published_post(
    pool: &AppPool,
    id: &str,
    user_id: &str,
) -> Result<Option<PublishedPost>, Error> {
    let row = sqlx::query!(
        r#"
        SELECT id, post_id, channel_id, user_id, published_at, ig_media_id, status, error_message, retry_count, last_retry_at, next_retry_at, max_retries, created_at, updated_at
        FROM published_posts
        WHERE id = ? AND user_id = ?
        "#,
        id, user_id
    )
    .fetch_optional(pool.inner())
    .await?;
    
    Ok(row.map(|r| PublishedPost {
        id: r.id.unwrap_or_default(),
        post_id: r.post_id,
        channel_id: r.channel_id,
        user_id: r.user_id,
        published_at: r.published_at as u64,
        ig_media_id: r.ig_media_id,
        status: r.status,
        error_message: r.error_message,
        retry_count: r.retry_count.unwrap_or(0),
        last_retry_at: r.last_retry_at.map(|t| t as u64),
        next_retry_at: r.next_retry_at.map(|t| t as u64),
        max_retries: r.max_retries.unwrap_or(3),
        created_at: r.created_at as u64,
        updated_at: r.updated_at as u64,
    }))
}

/// Get failed posts that are ready for retry
pub async fn get_failed_posts_for_retry(
    pool: &AppPool,
) -> Result<Vec<PublishedPost>, Error> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    
    let rows = sqlx::query!(
        r#"
        SELECT id, post_id, channel_id, user_id, published_at, ig_media_id, status, error_message, retry_count, last_retry_at, next_retry_at, max_retries, created_at, updated_at
        FROM published_posts
        WHERE status = 'failed'
          AND retry_count < max_retries
          AND (next_retry_at IS NULL OR next_retry_at <= ?)
        ORDER BY next_retry_at ASC NULLS FIRST, published_at ASC
        "#,
        now
    )
    .fetch_all(pool.inner())
    .await?;
    
    Ok(rows
        .into_iter()
        .map(|r| PublishedPost {
            id: r.id.unwrap_or_default(),
            post_id: r.post_id,
            channel_id: r.channel_id,
            user_id: r.user_id,
            published_at: r.published_at as u64,
            ig_media_id: r.ig_media_id,
            status: r.status,
            error_message: r.error_message,
            retry_count: r.retry_count.unwrap_or(0),
            last_retry_at: r.last_retry_at.map(|t| t as u64),
            next_retry_at: r.next_retry_at.map(|t| t as u64),
            max_retries: r.max_retries.unwrap_or(3),
            created_at: r.created_at as u64,
            updated_at: r.updated_at as u64,
        })
        .collect())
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
    
    sqlx::query!(
        r#"
        UPDATE published_posts
        SET retry_count = ?, last_retry_at = ?, next_retry_at = ?, updated_at = ?
        WHERE id = ?
        "#,
        retry_count,
        last_retry_at_i64,
        next_retry_at_i64,
        updated_at,
        id
    )
    .execute(pool.inner())
    .await?;
    
    Ok(())
}

