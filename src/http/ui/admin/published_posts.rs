use axum::{
    extract::Query,
    response::{Html, IntoResponse, Json},
};
use askama::Template;
use super::index::ChannelSidebar;
use crate::store::{published_posts, channels, posts};
use crate::http::context::HandlerContext;
use crate::http::error::AppError;
use serde::Deserialize;
// chrono types used in template formatting

#[derive(Template)]
#[template(path = "pages/admin/published/index.html.j2")]
pub struct PublishedPostsIndexTemplate {
    pub channels: Vec<ChannelSidebar>,
    pub new_channel_url: String,
    pub manage_channels_url: String,
    pub published_posts: Vec<PublishedPostDisplay>,
    pub stats: PublishedPostStatsDisplay,
    pub current_status_filter: Option<String>,
}

pub struct PublishedPostDisplay {
    pub id: String,
    pub post_id: String,
    pub channel_name: String,
    pub published_at_formatted: String,
    pub status: String,
    pub error_message: Option<String>,
    pub post_caption: Option<String>,
    pub post_media_url: Option<String>,
    pub retry_count: i64,
    pub max_retries: i64,
    pub next_retry_at_formatted: Option<String>,
}

pub struct PublishedPostStatsDisplay {
    pub total_published: i64,
    pub successful: i64,
    pub failed: i64,
    pub today: i64,
    pub this_week: i64,
    pub this_month: i64,
}

#[derive(Deserialize)]
pub struct PublishedPostsQuery {
    channel: Option<String>,
    status: Option<String>,
    limit: Option<i64>,
    offset: Option<i64>,
}

pub async fn published_posts_index(
    context: HandlerContext,
    Query(params): Query<PublishedPostsQuery>,
) -> Result<impl IntoResponse, AppError> {
    // Get stats
    let s = published_posts::get_published_post_stats(&context.state.pool, &context.user_id).await?;
    let stats = PublishedPostStatsDisplay {
        total_published: s.total_published,
        successful: s.successful,
        failed: s.failed,
        today: s.today,
        this_week: s.this_week,
        this_month: s.this_month,
    };

    // Get published posts
    let filters = published_posts::PublishedPostFilters {
        channel_id: params.channel.clone(),
        status: params.status.clone(),
        ..Default::default()
    };
    let published_list = published_posts::list_published_posts(
        &context.state.pool,
        &context.user_id,
        params.limit,
        params.offset,
        Some(filters),
    ).await?;

    // Get channel and post info for each published post
    let mut published_posts_display = Vec::new();
    
    for pub_post in published_list {
        // Get channel info
        let channel_name = channels::get_channel(&context.state.pool, &pub_post.channel_id, &context.user_id).await
            .ok()
            .flatten()
            .map(|ch| ch.name)
            .unwrap_or_else(|| format!("Channel {}", &pub_post.channel_id[..8.min(pub_post.channel_id.len())]));
        
        // Get post info if post still exists
        let (post_caption, post_media_url) = posts::get_post(&context.state.pool, &pub_post.post_id, &context.user_id).await
            .ok()
            .flatten()
            .map(|post| (Some(post.caption), post.media_url))
            .unwrap_or((None, None));
        
        // Format timestamp
        let published_at_formatted = chrono::DateTime::<chrono::Utc>::from_timestamp(pub_post.published_at as i64, 0)
            .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
            .unwrap_or_else(|| pub_post.published_at.to_string());
        
        // Format next retry timestamp
        let next_retry_at_formatted = pub_post.next_retry_at.map(|ts| {
            chrono::DateTime::<chrono::Utc>::from_timestamp(ts as i64, 0)
                .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
                .unwrap_or_else(|| ts.to_string())
        });
        
        published_posts_display.push(PublishedPostDisplay {
            id: pub_post.id,
            post_id: pub_post.post_id,
            channel_name,
            published_at_formatted,
            status: pub_post.status,
            error_message: pub_post.error_message,
            post_caption,
            post_media_url,
            retry_count: pub_post.retry_count,
            max_retries: pub_post.max_retries,
            next_retry_at_formatted,
        });
    }

    // Get channels for sidebar
    let ch_list = channels::list_channels(&context.state.pool, &context.user_id).await?;
    let channel_sidebars: Vec<ChannelSidebar> = ch_list.into_iter().map(|ch| {
        ChannelSidebar {
            id: ch.id.clone(),
            name: ch.name,
            url: format!("/admin/channels/{}", ch.id),
            icon: match ch.channel_type {
                crate::types::ChannelType::Instagram => "bi bi-instagram".to_string(),
            },
            active: params.channel.as_ref().map(|c| c == &ch.id).unwrap_or(false),
        }
    }).collect();

    let template = PublishedPostsIndexTemplate {
        channels: channel_sidebars,
        new_channel_url: "/admin/channels/new".to_string(),
        manage_channels_url: "/admin/channels/manage".to_string(),
        published_posts: published_posts_display,
        stats,
        current_status_filter: params.status,
    };

    let body = template
        .render()
        .map_err(|e| AppError::internal(&format!("Failed to render published posts index template: {}", e)))?;
    
    Ok(Html(body))
}

pub async fn published_posts_stats(
    context: HandlerContext,
) -> Result<impl IntoResponse, AppError> {
    let stats = published_posts::get_published_post_stats(&context.state.pool, &context.user_id).await?;
    
    Ok(Json(serde_json::json!({
        "total_published": stats.total_published,
        "successful": stats.successful,
        "failed": stats.failed,
        "today": stats.today,
        "this_week": stats.this_week,
        "this_month": stats.this_month,
    })))
}

