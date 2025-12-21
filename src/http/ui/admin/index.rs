use axum::response::{Html, IntoResponse};
use askama::Template;
use crate::http::context::HandlerContext;
use crate::http::error::AppError;

#[derive(Clone)]
pub struct ChannelSidebar {
    pub id: String,
    pub name: String,
    pub url: String,
    pub icon: String,
    pub active: bool,
}

pub struct ChannelError {
    #[allow(dead_code)]
    pub channel_id: String,
    pub channel_name: String,
    pub error_message: String,
    pub retry_count: i64,
    pub max_retries: i64,
    #[allow(dead_code)]
    pub next_retry_at: Option<u64>,
}

pub struct PostDisplay {
    pub post: crate::types::Post,
    pub channels: Vec<ChannelSidebar>,
    pub scheduled_time: Option<u64>,
    pub channel_errors: Vec<ChannelError>,
}

#[derive(Template)]
#[template(path = "pages/admin/index.html.j2")]
pub struct IndexTemplate {
    pub channels: Vec<ChannelSidebar>,
    pub new_channel_url: String,
    pub manage_channels_url: String,
    pub posts: Vec<PostDisplay>,
    pub queue_count: usize,
    pub drafts_count: usize,
    pub sent_count: usize,
}

pub async fn index(
    context: HandlerContext,
) -> Result<impl IntoResponse, AppError> {
    // Fetch posts from database
    let posts_data = crate::store::posts::list_scheduled_posts(&context.state.pool, &context.user_id)
        .await?;
    
    // Fetch channels for sidebar
    let user_channels = crate::store::channels::list_channels(&context.state.pool, &context.user_id)
        .await?;
    
    // Convert channels to ChannelSidebar format
    let channel_sidebars: Vec<ChannelSidebar> = user_channels
        .into_iter()
        .map(|ch| {
            let channel_id = ch.id.clone();
            ChannelSidebar {
                id: channel_id.clone(),
                name: ch.name,
                url: format!("/admin/channels/{}", channel_id),
                icon: ch.channel_type.icon_class().to_string(),
                active: false,
            }
        })
        .collect();
    
    // Fetch all channels for error mapping
    let all_channels = crate::store::channels::list_channels(&context.state.pool, &context.user_id).await?;
    let channel_map: std::collections::HashMap<String, String> = all_channels
        .iter()
        .map(|ch| (ch.id.clone(), ch.name.clone()))
        .collect();
    
    // Convert to PostDisplay format
    let mut posts: Vec<PostDisplay> = Vec::new();
    for (post, channels, scheduled_time) in posts_data {
        let channel_sidebars: Vec<ChannelSidebar> = channels
            .iter()
            .map(|ch| {
                let channel_id = ch.id.clone();
                ChannelSidebar {
                    id: channel_id.clone(),
                    name: ch.name.clone(),
                    url: format!("/admin/channels/{}", channel_id),
                    icon: ch.channel_type.icon_class().to_string(),
                    active: false,
                }
            })
            .collect();
        
        // Fetch errors for this post
        let channel_errors = match crate::store::published_posts::get_failed_posts_for_post(
            &context.state.pool,
            &post.id,
            &context.user_id,
        ).await {
            Ok(failed_posts) => {
                failed_posts
                    .into_iter()
                    .map(|pp| {
                        let channel_name = channel_map.get(&pp.channel_id)
                            .cloned()
                            .unwrap_or_else(|| pp.channel_id.clone());
                        ChannelError {
                            channel_id: pp.channel_id,
                            channel_name,
                            error_message: pp.error_message.unwrap_or_else(|| "Unknown error".to_string()),
                            retry_count: pp.retry_count,
                            max_retries: pp.max_retries,
                            next_retry_at: pp.next_retry_at,
                        }
                    })
                    .collect()
            }
            Err(e) => {
                tracing::warn!(?e, "Failed to fetch errors for post {}", post.id);
                Vec::new()
            }
        };
        
        posts.push(PostDisplay {
            post,
            channels: channel_sidebars,
            scheduled_time,
            channel_errors,
        });
    }
    
    let queue_count = posts.iter().filter(|p| p.scheduled_time.is_some()).count();
    
    let template = IndexTemplate {
        channels: channel_sidebars,
        new_channel_url: "/admin/channels/new".to_string(),
        manage_channels_url: "/admin/channels/manage".to_string(),
        posts,
        queue_count,
        drafts_count: 0, // TODO: Implement drafts
        sent_count: 0,    // TODO: Implement sent posts tracking
    };

    let body = template
        .render()
        .map_err(|e| AppError::internal(&format!("Failed to render template: {}", e)))?;
    
    Ok(Html(body))
}