use axum::{
    extract::{Path, Form},
    response::{Html, IntoResponse, Redirect},
};
use askama::Template;
use super::index::ChannelSidebar;
use crate::store::channels;
use crate::types::{Channel, ChannelType};
use crate::http::context::HandlerContext;
use crate::http::error::AppError;
use crate::utils::timestamp;
use serde::Deserialize;
use tracing::warn;

#[derive(Deserialize)]
pub struct ChannelForm {
    name: String,
    channel_type: String,
    access_token: Option<String>,
    user_ig_id: Option<String>,
}

#[derive(Template)]
#[template(path = "pages/admin/channels/index.html.j2")]
pub struct ChannelsIndexTemplate {
    pub channels: Vec<ChannelSidebar>,
    pub new_channel_url: String,
    pub manage_channels_url: String,
    pub all_channels: Vec<ChannelDisplay>,
}

pub struct ChannelDisplay {
    pub channel: Channel,
    pub has_config: bool,
}

#[derive(Template)]
#[template(path = "pages/admin/channels/new.html.j2")]
pub struct ChannelNewTemplate {
    pub channels: Vec<ChannelSidebar>,
    pub new_channel_url: String,
    pub manage_channels_url: String,
}

#[derive(Template)]
#[template(path = "pages/admin/channels/edit.html.j2")]
pub struct ChannelEditTemplate {
    pub channels: Vec<ChannelSidebar>,
    pub new_channel_url: String,
    pub manage_channels_url: String,
    pub channel: Option<ChannelDisplay>,
    pub access_token: Option<String>,
    pub user_ig_id: Option<String>,
}

impl ChannelEditTemplate {
    pub fn has_channel(&self) -> bool {
        self.channel.is_some()
    }
    
    pub fn channel_id(&self) -> String {
        self.channel.as_ref().map(|c| c.channel.id.clone()).unwrap_or_default()
    }
    
    pub fn channel_name(&self) -> String {
        self.channel.as_ref().map(|c| c.channel.name.clone()).unwrap_or_default()
    }
    
    pub fn is_instagram(&self) -> bool {
        use crate::types::ChannelType;
        self.channel.as_ref().map(|c| matches!(c.channel.channel_type, ChannelType::Instagram)).unwrap_or(false)
    }
    
    pub fn access_token_value(&self) -> String {
        self.access_token.clone().unwrap_or_default()
    }
    
    pub fn user_ig_id_value(&self) -> String {
        self.user_ig_id.clone().unwrap_or_default()
    }
}

pub async fn channels_index(
    context: HandlerContext,
) -> Result<impl IntoResponse, AppError> {
    // Fetch all channels for user
    let chs = channels::list_channels(&context.state.pool, &context.user_id).await?;
    let mut all_channels = Vec::new();
    for ch in chs {
        let has_config = channels::get_channel_config(&context.state.pool, &ch.id, &context.user_id)
            .await
            .map(|opt| opt.is_some())
            .unwrap_or(false);
        all_channels.push(ChannelDisplay {
            channel: ch,
            has_config,
        });
    }

    let template = ChannelsIndexTemplate {
        channels: vec![
            ChannelSidebar {
                id: "1".to_string(),
                name: "All Channels".to_string(),
                url: "/admin".to_string(),
                icon: "bi bi-grid-3x3-gap".to_string(),
                active: false,
            },
        ],
        new_channel_url: "/admin/channels/new".to_string(),
        manage_channels_url: "/admin/channels/manage".to_string(),
        all_channels,
    };

    let body = template
        .render()
        .map_err(|e| AppError::internal(&format!("Failed to render channels index template: {}", e)))?;
    
    Ok(Html(body))
}

pub async fn channel_new(
    _context: HandlerContext,
) -> Result<impl IntoResponse, AppError> {
    let template = ChannelNewTemplate {
        channels: vec![
            ChannelSidebar {
                id: "1".to_string(),
                name: "All Channels".to_string(),
                url: "/admin".to_string(),
                icon: "bi bi-grid-3x3-gap".to_string(),
                active: false,
            },
        ],
        new_channel_url: "/admin/channels/new".to_string(),
        manage_channels_url: "/admin/channels/manage".to_string(),
    };

    let body = template
        .render()
        .map_err(|e| AppError::internal(&format!("Failed to render channel new template: {}", e)))?;
    
    Ok(Html(body))
}

pub async fn channel_create(
    context: HandlerContext,
    Form(form): Form<ChannelForm>,
) -> Result<impl IntoResponse, AppError> {
    let now = timestamp::now();
    let channel_id = format!("channel_{}", now);

    let channel_type = match form.channel_type.as_str() {
        "Instagram" => ChannelType::Instagram,
        _ => {
            warn!("Unknown channel type: {}", form.channel_type);
            return Err(AppError::validation("Invalid channel type"));
        }
    };

    let channel = Channel {
        id: channel_id.clone(),
        user_id: context.user_id.clone(),
        name: form.name,
        channel_type,
        created_at: now,
        updated_at: now,
    };

    let access_token = form.access_token.unwrap_or_default();
    let user_ig_id = form.user_ig_id.unwrap_or_default();

    channels::create_channel(&context.state.pool, channel, access_token, user_ig_id).await?;
    
    Ok(Redirect::to("/admin/channels/manage"))
}

pub async fn channel_edit(
    context: HandlerContext,
    Path(channel_id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let channel_opt = channels::get_channel(&context.state.pool, &channel_id, &context.user_id).await?;
    let config_opt = channels::get_channel_config(&context.state.pool, &channel_id, &context.user_id).await?;

    let (channel_display, access_token, user_ig_id) = match (channel_opt, config_opt) {
        (Some(ch), Some((token, ig_id))) => {
            (
                Some(ChannelDisplay {
                    channel: ch,
                    has_config: true,
                }),
                Some(token),
                Some(ig_id),
            )
        }
        (Some(ch), None) => {
            (
                Some(ChannelDisplay {
                    channel: ch,
                    has_config: false,
                }),
                None,
                None,
            )
        }
        (None, _) => {
            warn!("Channel not found: {}", channel_id);
            (None, None, None)
        }
    };

    let template = ChannelEditTemplate {
        channels: vec![
            ChannelSidebar {
                id: "1".to_string(),
                name: "All Channels".to_string(),
                url: "/admin".to_string(),
                icon: "bi bi-grid-3x3-gap".to_string(),
                active: false,
            },
        ],
        new_channel_url: "/admin/channels/new".to_string(),
        manage_channels_url: "/admin/channels/manage".to_string(),
        channel: channel_display,
        access_token,
        user_ig_id,
    };

    let body = template
        .render()
        .map_err(|e| AppError::internal(&format!("Failed to render channel edit template: {}", e)))?;
    
    Ok(Html(body))
}

pub async fn channel_update(
    context: HandlerContext,
    Path(channel_id): Path<String>,
    Form(form): Form<ChannelForm>,
) -> Result<impl IntoResponse, AppError> {
    let existing_channel = channels::get_channel(&context.state.pool, &channel_id, &context.user_id).await?
        .ok_or_else(|| AppError::not_found("Channel"))?;

    let now = timestamp::now();
    let channel_type = match form.channel_type.as_str() {
        "Instagram" => ChannelType::Instagram,
        _ => {
            warn!("Unknown channel type: {}", form.channel_type);
            return Err(AppError::validation("Invalid channel type"));
        }
    };

    let updated_channel = Channel {
        id: channel_id.clone(),
        user_id: existing_channel.user_id,
        name: form.name,
        channel_type,
        created_at: existing_channel.created_at,
        updated_at: now,
    };

    channels::update_channel(
        &context.state.pool,
        updated_channel,
        form.access_token,
        form.user_ig_id,
        &context.user_id,
    )
    .await?;
    
    Ok(Redirect::to("/admin/channels/manage"))
}

pub async fn channel_delete(
    context: HandlerContext,
    Path(channel_id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    channels::delete_channel(&context.state.pool, &channel_id, &context.user_id).await?;
    
    Ok(Redirect::to("/admin/channels/manage"))
}

