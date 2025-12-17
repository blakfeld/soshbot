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

pub struct PostDisplay {
    pub post: crate::types::Post,
    pub channels: Vec<ChannelSidebar>,
    pub scheduled_time: Option<u64>,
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
                icon: match ch.channel_type {
                    crate::types::ChannelType::Instagram => "bi bi-instagram".to_string(),
                },
                active: false,
            }
        })
        .collect();
    
    // Convert to PostDisplay format
    let posts: Vec<PostDisplay> = posts_data
        .into_iter()
        .map(|(post, channels, scheduled_time)| {
            let channel_sidebars: Vec<ChannelSidebar> = channels
                .into_iter()
                .map(|ch| {
                    let channel_id = ch.id.clone();
                    ChannelSidebar {
                        id: channel_id.clone(),
                        name: ch.name,
                        url: format!("/admin/channels/{}", channel_id),
                        icon: match ch.channel_type {
                            crate::types::ChannelType::Instagram => "bi bi-instagram".to_string(),
                        },
                        active: false,
                    }
                })
                .collect();
            
            PostDisplay {
                post,
                channels: channel_sidebars,
                scheduled_time,
            }
        })
        .collect();
    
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