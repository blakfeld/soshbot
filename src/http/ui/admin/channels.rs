use axum::{
    extract::{Path, Form, Query},
    response::{Html, IntoResponse, Redirect},
};
use axum::http::HeaderMap;
use askama::Template;
use super::index::ChannelSidebar;
use crate::store::{channels, posts};
use crate::types::{Channel, ChannelType, Post};
use crate::utils::conversions::format_timestamp;
use crate::http::context::HandlerContext;
use crate::http::error::AppError;
use crate::utils::timestamp;
use crate::services::instagram::oauth::{InstagramOAuthConfig, generate_auth_url, exchange_code_for_token, get_instagram_business_account_id};
use crate::services::facebook::oauth::{FacebookOAuthConfig, generate_auth_url as generate_facebook_auth_url, exchange_code_for_token as exchange_facebook_code_for_token, get_user_pages};
use crate::services::threads::oauth::{ThreadsOAuthConfig, generate_auth_url as generate_threads_auth_url, exchange_code_for_token as exchange_threads_code_for_token, get_threads_user_id};
use crate::services::x::oauth::{XOAuthConfig, generate_auth_url as generate_x_auth_url, exchange_code_for_token as exchange_x_code_for_token, get_x_user_id};
use crate::services::mastodon::oauth::{MastodonOAuthConfig, generate_auth_url as generate_mastodon_auth_url, exchange_code_for_token as exchange_mastodon_code_for_token, get_mastodon_account};
use crate::services::bluesky::auth::{authenticate as bluesky_authenticate};
use serde::Deserialize;
use serde_json;
use base64::Engine;
use tracing::{warn, error, info};

/// Build sidebar channels list with consistent sorting:
/// - "All Channels" is always first
/// - User channels are sorted alphabetically by name
/// - The specified active_channel_id (if any) is marked as active
fn build_sidebar_channels(
    user_channels: Vec<Channel>,
    active_channel_id: Option<&str>,
) -> Vec<ChannelSidebar> {
    let mut sidebar_channels = vec![
        ChannelSidebar {
            id: "all".to_string(),
            name: "All Channels".to_string(),
            url: "/admin/channels/manage".to_string(),
            icon: "bi bi-grid-3x3-gap".to_string(),
            active: active_channel_id.is_none() || active_channel_id == Some("all"),
        },
    ];
    
    // Sort channels by name to ensure consistent ordering
    let mut sorted_channels = user_channels;
    sorted_channels.sort_by(|a, b| a.name.cmp(&b.name));
    
    // Add all user channels to sidebar
    for ch in sorted_channels {
        let is_active = active_channel_id.map(|id| id == ch.id).unwrap_or(false);
        sidebar_channels.push(ChannelSidebar {
            id: ch.id.clone(),
            name: ch.name,
            url: format!("/admin/channels/{}", ch.id),
            icon: ch.channel_type.icon_class().to_string(),
            active: is_active,
        });
    }
    
    sidebar_channels
}

#[derive(Deserialize)]
pub struct ChannelForm {
    name: String,
    channel_type: String,
    access_token: Option<String>,
    user_ig_id: Option<String>,
    enable_threads: Option<String>, // "on" when checkbox is checked, None when unchecked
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
    pub post_count: usize,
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
    #[allow(dead_code)]
    pub access_token: Option<String>,
    pub user_ig_id: Option<String>,
    pub has_config: bool,
    pub has_channel: bool,
    pub is_instagram: bool,
    pub is_x: bool,
    pub has_user_ig_id: bool,
    pub enable_threads: bool,
}

impl ChannelEditTemplate {
    #[allow(dead_code)]
    pub fn has_channel(&self) -> bool {
        self.channel.is_some()
    }
    
    pub fn channel_id(&self) -> String {
        self.channel.as_ref().map(|c| c.channel.id.clone()).unwrap_or_default()
    }
    
    pub fn channel_name(&self) -> String {
        self.channel.as_ref().map(|c| c.channel.name.clone()).unwrap_or_default()
    }
    
    #[allow(dead_code)]
    pub fn is_instagram(&self) -> bool {
        use crate::types::ChannelType;
        self.channel.as_ref().map(|c| c.channel.channel_type == ChannelType::Instagram).unwrap_or(false)
    }
    
    
    #[allow(dead_code)]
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
    // Fetch all channels for user
    let chs = channels::list_channels(&context.state.pool, &context.user_id).await?;
    let mut all_channels = Vec::new();
    for ch in chs {
        let has_config = channels::get_channel_config(&context.state.pool, &ch.id, &context.user_id)
            .await
            .map(|opt| opt.is_some())
            .unwrap_or(false);
        
        // Get post count for this channel
        let channel_posts = posts::list_posts_for_channel(&context.state.pool, &context.user_id, &ch.id)
            .await
            .unwrap_or_default();
        let post_count = channel_posts.len();
        
        all_channels.push(ChannelDisplay {
            channel: ch,
            has_config,
            post_count,
        });
    }

    // Build sidebar with all channels - "All Channels" is active on this page
    let user_channels: Vec<Channel> = all_channels.iter().map(|cd| cd.channel.clone()).collect();
    let sidebar_channels = build_sidebar_channels(user_channels, Some("all"));

    let template = ChannelsIndexTemplate {
        channels: sidebar_channels,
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
    context: HandlerContext,
) -> Result<impl IntoResponse, AppError> {
    // Build sidebar with all channels
    // Build sidebar with all channels
    let user_channels = channels::list_channels(&context.state.pool, &context.user_id).await?;
    let sidebar_channels = build_sidebar_channels(user_channels, None);
    
    let template = ChannelNewTemplate {
        channels: sidebar_channels,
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

    let channel_type = ChannelType::parse(&form.channel_type);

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
            // Get post count for this channel
            let channel_posts = posts::list_posts_for_channel(&context.state.pool, &context.user_id, &ch.id)
                .await
                .unwrap_or_default();
            let post_count = channel_posts.len();
            
            (
                Some(ChannelDisplay {
                    channel: ch,
                    has_config: true,
                    post_count,
                }),
                Some(token),
                Some(ig_id),
            )
        }
        (Some(ch), None) => {
            // Get post count for this channel
            let channel_posts = posts::list_posts_for_channel(&context.state.pool, &context.user_id, &ch.id)
                .await
                .unwrap_or_default();
            let post_count = channel_posts.len();
            
            (
                Some(ChannelDisplay {
                    channel: ch,
                    has_config: false,
                    post_count,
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

    let has_config = channel_display.as_ref().map(|c| c.has_config).unwrap_or(false);
    let has_channel = channel_display.is_some();
    let is_instagram = channel_display.as_ref()
        .map(|c| c.channel.channel_type == ChannelType::Instagram)
        .unwrap_or(false);
    let is_x = channel_display.as_ref()
        .map(|c| c.channel.channel_type == ChannelType::X)
        .unwrap_or(false);
    let has_user_ig_id = user_ig_id.is_some() && !user_ig_id.as_ref().unwrap().is_empty();
    
    // Get config_data for X thread settings
    let enable_threads = if is_x {
        channels::get_channel_config_data(&context.state.pool, &channel_id, &context.user_id)
            .await
            .ok()
            .flatten()
            .and_then(|data| data.get("enable_threads").and_then(|v| v.as_bool()))
            .unwrap_or(false)
    } else {
        false
    };
    
    // Build sidebar with all channels, marking the current one as active
    let user_channels = channels::list_channels(&context.state.pool, &context.user_id).await?;
    let sidebar_channels = build_sidebar_channels(user_channels, channel_display.as_ref().map(|cd| cd.channel.id.as_str()));
    
    let template = ChannelEditTemplate {
        channels: sidebar_channels,
        new_channel_url: "/admin/channels/new".to_string(),
        manage_channels_url: "/admin/channels/manage".to_string(),
        channel: channel_display,
        access_token,
        user_ig_id,
        has_config,
        has_channel,
        is_instagram,
        is_x,
        has_user_ig_id,
        enable_threads,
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
    let channel_type = ChannelType::parse(&form.channel_type);

    let updated_channel = Channel {
        id: channel_id.clone(),
        user_id: existing_channel.user_id,
        name: form.name,
        channel_type,
        created_at: existing_channel.created_at,
        updated_at: now,
    };

    // Handle config_data updates (e.g., enable_threads for X channels)
    let mut config_data = channels::get_channel_config_data(&context.state.pool, &channel_id, &context.user_id)
        .await?
        .unwrap_or_else(|| serde_json::json!({}));
    
    // Update enable_threads for X channels
    if updated_channel.channel_type == ChannelType::X {
        config_data["enable_threads"] = serde_json::json!(form.enable_threads.is_some());
    }
    
    // Only update channel config if access_token and user_ig_id are provided
    // (This won't happen with OAuth flow, but kept for backward compatibility)
    channels::update_channel(
        &context.state.pool,
        updated_channel,
        form.access_token,
        form.user_ig_id,
        Some(config_data),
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

pub struct PostWithSchedule {
    pub post: Post,
    pub schedule_time: Option<String>,
}

#[derive(Template)]
#[template(path = "pages/admin/channels/posts.html.j2")]
pub struct ChannelPostsTemplate {
    pub channels: Vec<ChannelSidebar>,
    pub new_channel_url: String,
    pub manage_channels_url: String,
    pub channel: Channel,
    pub posts: Vec<PostWithSchedule>,
}

/// Show all posts for a specific channel
pub async fn channel_posts(
    context: HandlerContext,
    Path(channel_id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    // Verify channel exists and belongs to user
    let channel = channels::get_channel(&context.state.pool, &channel_id, &context.user_id).await?
        .ok_or_else(|| AppError::not_found("Channel"))?;

    // Get posts for this channel
    let channel_posts_raw = posts::list_posts_for_channel(&context.state.pool, &context.user_id, &channel_id).await?;
    
    // Format posts with formatted schedule times
    let channel_posts: Vec<PostWithSchedule> = channel_posts_raw
        .into_iter()
        .map(|(post, schedule_time)| {
            let schedule_time_formatted = schedule_time.map(format_timestamp);
            PostWithSchedule {
                post,
                schedule_time: schedule_time_formatted,
            }
        })
        .collect();

    // Build sidebar with all channels, marking the current one as active
    let user_channels = channels::list_channels(&context.state.pool, &context.user_id).await?;
    let sidebar_channels = build_sidebar_channels(user_channels, Some(&channel_id));

    let template = ChannelPostsTemplate {
        channels: sidebar_channels,
        new_channel_url: "/admin/channels/new".to_string(),
        manage_channels_url: "/admin/channels/manage".to_string(),
        channel,
        posts: channel_posts,
    };

    let body = template
        .render()
        .map_err(|e| AppError::internal(&format!("Failed to render channel posts template: {}", e)))?;
    
    Ok(Html(body))
}

#[derive(Deserialize)]
pub struct OAuthState {
    pub channel_name: String,
}

#[derive(Deserialize)]
pub struct OAuthCallback {
    pub code: Option<String>,
    pub state: Option<String>,
    pub error: Option<String>,
    pub error_reason: Option<String>,
}

/// Initiate Instagram OAuth flow
pub async fn instagram_oauth_initiate(
    context: HandlerContext,
    Query(params): Query<OAuthState>,
) -> Result<impl IntoResponse, AppError> {
    let config = InstagramOAuthConfig::from_env()
        .map_err(|e| {
            error!("OAuth config error: {}", e);
            AppError::internal(&format!("OAuth configuration error: {}. Please ensure INSTAGRAM_APP_ID, INSTAGRAM_APP_SECRET, and INSTAGRAM_REDIRECT_URI are set.", e))
        })?;

    // Log redirect URI for debugging (without exposing secret)
    info!("Initiating Instagram OAuth with redirect_uri: {}", config.redirect_uri);
    info!("Using Instagram App ID: {}", config.app_id);

    // Encode state as JSON and base64 - include redirect_uri so we use the EXACT same
    // string in the token exchange (Meta is strict about byte-for-byte match)
    let state_data = serde_json::json!({
        "user_id": context.user_id,
        "channel_name": params.channel_name,
        "redirect_uri": config.redirect_uri,
    });
    let state_json = serde_json::to_string(&state_data)
        .map_err(|e| AppError::internal(&format!("Failed to encode state: {}", e)))?;
    let state = base64::engine::general_purpose::STANDARD.encode(state_json);

    let auth_url = generate_auth_url(&config, &state)
        .map_err(|e| {
            error!("Failed to generate OAuth URL: {}", e);
            AppError::internal(&format!("Failed to generate OAuth URL: {}", e))
        })?;
    
    info!("Redirecting to OAuth URL");
    Ok(Redirect::to(&auth_url))
}

/// Build redirect_uri from request headers - ensures we send exactly what
/// Instagram used when redirecting, avoiding any config/environment mismatches.
fn build_redirect_uri_from_headers(headers: &HeaderMap) -> String {
    let host = headers
        .get("host")
        .and_then(|v: &axum::http::HeaderValue| v.to_str().ok())
        .unwrap_or("localhost")
        .to_string();
    let scheme = headers
        .get("x-forwarded-proto")
        .and_then(|v: &axum::http::HeaderValue| v.to_str().ok())
        .unwrap_or("https");
    format!("{}://{}/admin/channels/instagram/oauth/callback", scheme, host)
}

/// Handle Instagram OAuth callback
pub async fn instagram_oauth_callback(
    context: HandlerContext,
    headers: HeaderMap,
    Query(params): Query<OAuthCallback>,
) -> Result<impl IntoResponse, AppError> {
    // Check for OAuth errors
    if let Some(error) = params.error {
        error!("OAuth error: {} - {:?}", error, params.error_reason);
        
        // Provide specific guidance for common errors
        let error_lower = error.to_lowercase();
        if error_lower.contains("insufficient") || error_lower.contains("developer role") || error_lower.contains("role") {
            return Err(AppError::validation(
                "Insufficient Developer Role. To fix this:\n\n\
                1. Go to https://developers.facebook.com/apps\n\
                2. Select your app\n\
                3. Go to Roles > Roles\n\
                4. Add yourself (or the Instagram account owner) as:\n\
                   - Administrator, OR\n\
                   - Developer, OR\n\
                   - Tester\n\
                5. If your app is in Development mode:\n\
                   - Go to Settings > Basic\n\
                   - Scroll to 'App Mode'\n\
                   - Add the Instagram account as a Test User, OR\n\
                   - Switch to Live mode (if your app is ready)\n\
                6. Wait a few minutes for changes to take effect\n\
                7. Try connecting again\n\n\
                Note: The Instagram account you're trying to connect must be associated with the Meta App."
            ));
        }
        
        return Err(AppError::validation(&format!(
            "OAuth authorization failed: {}{}",
            error,
            if let Some(reason) = params.error_reason {
                format!(" ({})", reason)
            } else {
                String::new()
            }
        )));
    }

    // Get code and state
    let code = params.code.ok_or_else(|| AppError::validation("Missing authorization code"))?;
    let state = params.state.ok_or_else(|| AppError::validation("Missing state parameter"))?;

    // Decode state
    let state_json = base64::engine::general_purpose::STANDARD.decode(&state)
        .map_err(|e| AppError::validation(&format!("Invalid state parameter: {}", e)))?;
    let state_data: serde_json::Value = serde_json::from_slice(&state_json)
        .map_err(|e| AppError::validation(&format!("Invalid state data: {}", e)))?;

    let user_id = state_data["user_id"]
        .as_str()
        .ok_or_else(|| AppError::validation("Invalid state: missing user_id"))?;
    let channel_name = state_data["channel_name"]
        .as_str()
        .ok_or_else(|| AppError::validation("Invalid state: missing channel_name"))?;

    // Verify user_id matches the authenticated user
    if user_id != context.user_id {
        return Err(AppError::unauthorized());
    }

    // Use redirect_uri from state - this is the EXACT string we put in the auth URL,
    // guaranteeing byte-for-byte match (Meta rejects if they differ at all)
    let redirect_uri = state_data["redirect_uri"]
        .as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| build_redirect_uri_from_headers(&headers));
    info!("Instagram callback: using redirect_uri from state: {}", redirect_uri);

    let config = InstagramOAuthConfig::from_env()
        .map_err(|e| AppError::internal(&format!("OAuth configuration error: {}", e)))?;

    let access_token = exchange_code_for_token(&config, &code, Some(&redirect_uri))
        .await
        .map_err(|e| {
            let error_msg = e.to_string();
            // These are user-facing errors that should be shown
            AppError::validation(&format!("Failed to connect your Instagram account: {}", error_msg))
        })?;

    // Get Instagram Business Account ID
    let user_ig_id = get_instagram_business_account_id(&access_token)
        .await
        .map_err(|e| {
            // Extract the error message - these are user-facing errors that should be shown
            let error_msg = e.to_string();
            // Check if this is a user-facing error (like missing Instagram account)
            if error_msg.contains("No Instagram Business Account") 
                || error_msg.contains("No Facebook pages found")
                || error_msg.contains("Failed to access your Facebook pages") {
                AppError::validation(&error_msg)
            } else {
                // For other errors, still show the message but as validation error
                // so the user can see what went wrong
                AppError::validation(&format!("Failed to connect Instagram account: {}", error_msg))
            }
        })?;

    // Create channel with credentials
    let now = timestamp::now();
    let channel_id = format!("channel_{}", now);

    let channel = Channel {
        id: channel_id.clone(),
        user_id: context.user_id.clone(),
        name: channel_name.to_string(),
        channel_type: ChannelType::Instagram,
        created_at: now,
        updated_at: now,
    };

    channels::create_channel(&context.state.pool, channel, access_token, user_ig_id).await?;

    Ok(Redirect::to("/admin/channels/manage"))
}

/// Initiate Facebook OAuth flow
pub async fn facebook_oauth_initiate(
    context: HandlerContext,
    Query(params): Query<OAuthState>,
) -> Result<impl IntoResponse, AppError> {
    let config = FacebookOAuthConfig::from_env()
        .map_err(|e| {
            error!("Facebook OAuth config error: {}", e);
            AppError::internal(&format!("OAuth configuration error: {}. Please ensure FACEBOOK_APP_ID, FACEBOOK_APP_SECRET, and FACEBOOK_REDIRECT_URI are set.", e))
        })?;

    info!("Initiating Facebook OAuth with redirect_uri: {}", config.redirect_uri);
    info!("Using Facebook App ID: {}", config.app_id);

    // Encode state as JSON and base64
    let state_data = serde_json::json!({
        "user_id": context.user_id,
        "channel_name": params.channel_name,
    });
    let state_json = serde_json::to_string(&state_data)
        .map_err(|e| AppError::internal(&format!("Failed to encode state: {}", e)))?;
    let state = base64::engine::general_purpose::STANDARD.encode(state_json);

    let auth_url = generate_facebook_auth_url(&config, &state)
        .map_err(|e| {
            error!("Failed to generate Facebook OAuth URL: {}", e);
            AppError::internal(&format!("Failed to generate OAuth URL: {}", e))
        })?;
    
    info!("Redirecting to Facebook OAuth URL");
    Ok(Redirect::to(&auth_url))
}

/// Handle Facebook OAuth callback
pub async fn facebook_oauth_callback(
    context: HandlerContext,
    Query(params): Query<OAuthCallback>,
) -> Result<impl IntoResponse, AppError> {
    // Check for OAuth errors
    if let Some(error) = params.error {
        error!("Facebook OAuth error: {} - {:?}", error, params.error_reason);
        return Err(AppError::validation(&format!(
            "OAuth authorization failed: {}",
            error
        )));
    }

    // Get code and state
    let code = params.code.ok_or_else(|| AppError::validation("Missing authorization code"))?;
    let state = params.state.ok_or_else(|| AppError::validation("Missing state parameter"))?;

    // Decode state
    let state_json = base64::engine::general_purpose::STANDARD.decode(&state)
        .map_err(|e| AppError::validation(&format!("Invalid state parameter: {}", e)))?;
    let state_data: serde_json::Value = serde_json::from_slice(&state_json)
        .map_err(|e| AppError::validation(&format!("Invalid state data: {}", e)))?;

    let user_id = state_data["user_id"]
        .as_str()
        .ok_or_else(|| AppError::validation("Invalid state: missing user_id"))?;
    let channel_name = state_data["channel_name"]
        .as_str()
        .ok_or_else(|| AppError::validation("Invalid state: missing channel_name"))?;

    // Verify user_id matches the authenticated user
    if user_id != context.user_id {
        return Err(AppError::unauthorized());
    }

    // Exchange code for access token
    let config = FacebookOAuthConfig::from_env()
        .map_err(|e| AppError::internal(&format!("OAuth configuration error: {}", e)))?;

    let user_access_token = exchange_facebook_code_for_token(&config, &code)
        .await
        .map_err(|e| {
            let error_msg = e.to_string();
            AppError::validation(&format!("Failed to connect your Facebook account: {}", error_msg))
        })?;

    // Get user's Facebook Pages
    let pages = get_user_pages(&user_access_token)
        .await
        .map_err(|e| {
            let error_msg = e.to_string();
            AppError::validation(&format!("Failed to get your Facebook pages: {}", error_msg))
        })?;

    if pages.is_empty() {
        return Err(AppError::validation(
            "No Facebook pages found. Please ensure you have at least one page that you manage."
        ));
    }

    // If only one page, auto-select it. Otherwise, show selection page
    if pages.len() == 1 {
        let selected_page = &pages[0];
        let page_access_token = selected_page.access_token.clone();
        let page_id = selected_page.id.clone();
        let page_name = selected_page.name.clone();

        // Create channel with page access token and page_id in config_data
        let now = timestamp::now();
        let channel_id = format!("channel_{}", now);

        let channel = Channel {
            id: channel_id.clone(),
            user_id: context.user_id.clone(),
            name: format!("{} ({})", channel_name, page_name),
            channel_type: ChannelType::Facebook,
            created_at: now,
            updated_at: now,
        };

        // Store page_id in config_data
        let config_data = serde_json::json!({
            "page_id": page_id,
            "page_name": page_name,
        });

        channels::create_channel_with_config(
            &context.state.pool,
            channel,
            page_access_token,
            page_id,
            Some(config_data),
        ).await?;

        Ok(Redirect::to("/admin/channels/manage"))
    } else {
        // Show page selection UI
        // Store pages and access token in session/state for selection
        // For now, encode in state and pass to selection page
        let pages_json = serde_json::to_string(&pages)
            .map_err(|e| AppError::internal(&format!("Failed to serialize pages: {}", e)))?;
        
        let selection_state = serde_json::json!({
            "user_id": context.user_id,
            "channel_name": channel_name,
            "user_access_token": user_access_token,
            "pages": pages_json,
        });
        let selection_state_encoded = base64::engine::general_purpose::STANDARD.encode(
            serde_json::to_string(&selection_state)
                .map_err(|e| AppError::internal(&format!("Failed to encode state: {}", e)))?
        );

        Ok(Redirect::to(&format!("/admin/channels/facebook/select-page?state={}", selection_state_encoded)))
    }
}

#[derive(Template)]
#[template(path = "pages/admin/channels/facebook_page_selection.html.j2")]
struct FacebookPageSelectionTemplate {
    pub channels: Vec<ChannelSidebar>,
    pub new_channel_url: String,
    pub manage_channels_url: String,
    pub pages: Vec<crate::services::facebook::types::FacebookPage>,
    pub user_access_token: String,
    pub channel_name: String,
    pub state: String,
}

/// Show Facebook page selection page
pub async fn facebook_page_selection(
    context: HandlerContext,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    let state_encoded = params.get("state")
        .ok_or_else(|| AppError::validation("Missing state parameter"))?;
    
    let state_json = base64::engine::general_purpose::STANDARD.decode(state_encoded)
        .map_err(|e| AppError::validation(&format!("Invalid state: {}", e)))?;
    let state_data: serde_json::Value = serde_json::from_slice(&state_json)
        .map_err(|e| AppError::validation(&format!("Invalid state data: {}", e)))?;

    let user_id = state_data["user_id"]
        .as_str()
        .ok_or_else(|| AppError::validation("Invalid state: missing user_id"))?;
    let channel_name = state_data["channel_name"]
        .as_str()
        .ok_or_else(|| AppError::validation("Invalid state: missing channel_name"))?;
    let user_access_token = state_data["user_access_token"]
        .as_str()
        .ok_or_else(|| AppError::validation("Invalid state: missing user_access_token"))?;
    
    let pages_json: String = state_data["pages"]
        .as_str()
        .ok_or_else(|| AppError::validation("Invalid state: missing pages"))?
        .to_string();
    let pages: Vec<crate::services::facebook::types::FacebookPage> = serde_json::from_str(&pages_json)
        .map_err(|e| AppError::internal(&format!("Failed to parse pages: {}", e)))?;

    // Verify user_id matches
    if user_id != context.user_id {
        return Err(AppError::unauthorized());
    }

    let user_channels = channels::list_channels(&context.state.pool, &context.user_id).await?;
    let sidebar_channels = build_sidebar_channels(user_channels, None);

    let template = FacebookPageSelectionTemplate {
        channels: sidebar_channels,
        new_channel_url: "/admin/channels/new".to_string(),
        manage_channels_url: "/admin/channels/manage".to_string(),
        pages,
        user_access_token: user_access_token.to_string(),
        channel_name: channel_name.to_string(),
        state: state_encoded.clone(),
    };

    let body = template
        .render()
        .map_err(|e| AppError::internal(&format!("Failed to render page selection template: {}", e)))?;
    
    Ok(Html(body))
}

#[derive(Deserialize)]
pub struct FacebookPageSelectionForm {
    user_access_token: String,
    channel_name: String,
    page_id: String,
    state: String,
}

/// Handle Facebook page selection submission
pub async fn facebook_page_selection_submit(
    context: HandlerContext,
    Form(form): Form<FacebookPageSelectionForm>,
) -> Result<impl IntoResponse, AppError> {
    // Decode state to verify
    let state_json = base64::engine::general_purpose::STANDARD.decode(&form.state)
        .map_err(|e| AppError::validation(&format!("Invalid state: {}", e)))?;
    let state_data: serde_json::Value = serde_json::from_slice(&state_json)
        .map_err(|e| AppError::validation(&format!("Invalid state data: {}", e)))?;

    let user_id = state_data["user_id"]
        .as_str()
        .ok_or_else(|| AppError::validation("Invalid state: missing user_id"))?;

    if user_id != context.user_id {
        return Err(AppError::unauthorized());
    }

    // Get pages again to find the selected page
    let pages = get_user_pages(&form.user_access_token)
        .await
        .map_err(|e| AppError::internal(&format!("Failed to get pages: {}", e)))?;

    let selected_page = pages.iter()
        .find(|p| p.id == form.page_id)
        .ok_or_else(|| AppError::validation("Selected page not found"))?;

    let page_access_token = selected_page.access_token.clone();
    let page_id = selected_page.id.clone();
    let page_name = selected_page.name.clone();

    // Create channel with page access token and page_id in config_data
    let now = timestamp::now();
    let channel_id = format!("channel_{}", now);

    let channel = Channel {
        id: channel_id.clone(),
        user_id: context.user_id.clone(),
        name: format!("{} ({})", form.channel_name, page_name),
        channel_type: ChannelType::Facebook,
        created_at: now,
        updated_at: now,
    };

    // Store page_id in config_data
    let config_data = serde_json::json!({
        "page_id": page_id,
        "page_name": page_name,
    });

    channels::create_channel_with_config(
        &context.state.pool,
        channel,
        page_access_token,
        page_id,
        Some(config_data),
    ).await?;

    Ok(Redirect::to("/admin/channels/manage"))
}

/// Initiate Threads OAuth flow
pub async fn threads_oauth_initiate(
    context: HandlerContext,
    Query(params): Query<OAuthState>,
) -> Result<impl IntoResponse, AppError> {
    let config = ThreadsOAuthConfig::from_env()
        .map_err(|e| {
            error!("Threads OAuth config error: {}", e);
            AppError::internal(&format!("OAuth configuration error: {}. Please ensure THREADS_APP_ID (or INSTAGRAM_APP_ID), THREADS_APP_SECRET (or INSTAGRAM_APP_SECRET), and THREADS_REDIRECT_URI are set.", e))
        })?;

    info!("Initiating Threads OAuth with redirect_uri: {}", config.redirect_uri);
    info!("Using Threads App ID: {}", config.app_id);

    // Encode state as JSON and base64
    let state_data = serde_json::json!({
        "user_id": context.user_id,
        "channel_name": params.channel_name,
    });
    let state_json = serde_json::to_string(&state_data)
        .map_err(|e| AppError::internal(&format!("Failed to encode state: {}", e)))?;
    let state = base64::engine::general_purpose::STANDARD.encode(state_json);

    let auth_url = generate_threads_auth_url(&config, &state)
        .map_err(|e| {
            error!("Failed to generate Threads OAuth URL: {}", e);
            AppError::internal(&format!("Failed to generate OAuth URL: {}", e))
        })?;
    
    info!("Redirecting to Threads OAuth URL");
    Ok(Redirect::to(&auth_url))
}

/// Handle Threads OAuth callback
pub async fn threads_oauth_callback(
    context: HandlerContext,
    Query(params): Query<OAuthCallback>,
) -> Result<impl IntoResponse, AppError> {
    // Check for OAuth errors
    if let Some(error) = params.error {
        error!("Threads OAuth error: {} - {:?}", error, params.error_reason);
        return Err(AppError::validation(&format!(
            "OAuth authorization failed: {}",
            error
        )));
    }

    // Get code and state
    let code = params.code.ok_or_else(|| AppError::validation("Missing authorization code"))?;
    let state = params.state.ok_or_else(|| AppError::validation("Missing state parameter"))?;

    // Decode state
    let state_json = base64::engine::general_purpose::STANDARD.decode(&state)
        .map_err(|e| AppError::validation(&format!("Invalid state parameter: {}", e)))?;
    let state_data: serde_json::Value = serde_json::from_slice(&state_json)
        .map_err(|e| AppError::validation(&format!("Invalid state data: {}", e)))?;

    let user_id = state_data["user_id"]
        .as_str()
        .ok_or_else(|| AppError::validation("Invalid state: missing user_id"))?;
    let channel_name = state_data["channel_name"]
        .as_str()
        .ok_or_else(|| AppError::validation("Invalid state: missing channel_name"))?;

    // Verify user_id matches the authenticated user
    if user_id != context.user_id {
        return Err(AppError::unauthorized());
    }

    // Exchange code for access token
    let config = ThreadsOAuthConfig::from_env()
        .map_err(|e| AppError::internal(&format!("OAuth configuration error: {}", e)))?;

    let access_token = exchange_threads_code_for_token(&config, &code)
        .await
        .map_err(|e| {
            let error_msg = e.to_string();
            AppError::validation(&format!("Failed to connect your Threads account: {}", error_msg))
        })?;

    // Get Threads user ID
    let threads_user_id = get_threads_user_id(&access_token)
        .await
        .map_err(|e| {
            let error_msg = e.to_string();
            AppError::validation(&format!("Failed to get your Threads account information: {}", error_msg))
        })?;

    // Create channel with credentials
    let now = timestamp::now();
    let channel_id = format!("channel_{}", now);

    let channel = Channel {
        id: channel_id.clone(),
        user_id: context.user_id.clone(),
        name: channel_name.to_string(),
        channel_type: ChannelType::Threads,
        created_at: now,
        updated_at: now,
    };

    channels::create_channel(&context.state.pool, channel, access_token, threads_user_id).await?;

    Ok(Redirect::to("/admin/channels/manage"))
}

/// Initiate X (Twitter) OAuth flow
pub async fn x_oauth_initiate(
    context: HandlerContext,
    Query(params): Query<OAuthState>,
) -> Result<impl IntoResponse, AppError> {
    let config = XOAuthConfig::from_env()
        .map_err(|e| {
            error!("X OAuth config error: {}", e);
            AppError::internal(&format!("OAuth configuration error: {}. Please ensure X_CLIENT_ID, X_CLIENT_SECRET, and X_REDIRECT_URI are set.", e))
        })?;

    info!("Initiating X OAuth with redirect_uri: {}", config.redirect_uri);
    info!("Using X Client ID: {}", config.client_id);

    // Encode state as JSON and base64
    let state_data = serde_json::json!({
        "user_id": context.user_id,
        "channel_name": params.channel_name,
    });
    let state_json = serde_json::to_string(&state_data)
        .map_err(|e| AppError::internal(&format!("Failed to encode state: {}", e)))?;
    let state = base64::engine::general_purpose::STANDARD.encode(state_json);

    let auth_url = generate_x_auth_url(&config, &state)
        .map_err(|e| {
            error!("Failed to generate X OAuth URL: {}", e);
            AppError::internal(&format!("Failed to generate OAuth URL: {}", e))
        })?;
    
    info!("Redirecting to X OAuth URL");
    Ok(Redirect::to(&auth_url))
}

/// Handle X (Twitter) OAuth callback
pub async fn x_oauth_callback(
    context: HandlerContext,
    Query(params): Query<OAuthCallback>,
) -> Result<impl IntoResponse, AppError> {
    // Check for OAuth errors
    if let Some(error) = params.error {
        error!("X OAuth error: {} - {:?}", error, params.error_reason);
        return Err(AppError::validation(&format!(
            "OAuth authorization failed: {}",
            error
        )));
    }

    // Get code and state
    let code = params.code.ok_or_else(|| AppError::validation("Missing authorization code"))?;
    let state = params.state.ok_or_else(|| AppError::validation("Missing state parameter"))?;

    // Decode state
    let state_json = base64::engine::general_purpose::STANDARD.decode(&state)
        .map_err(|e| AppError::validation(&format!("Invalid state parameter: {}", e)))?;
    let state_data: serde_json::Value = serde_json::from_slice(&state_json)
        .map_err(|e| AppError::validation(&format!("Invalid state data: {}", e)))?;

    let user_id = state_data["user_id"]
        .as_str()
        .ok_or_else(|| AppError::validation("Invalid state: missing user_id"))?;
    let channel_name = state_data["channel_name"]
        .as_str()
        .ok_or_else(|| AppError::validation("Invalid state: missing channel_name"))?;

    // Verify user_id matches the authenticated user
    if user_id != context.user_id {
        return Err(AppError::unauthorized());
    }

    // Exchange code for access token
    let config = XOAuthConfig::from_env()
        .map_err(|e| AppError::internal(&format!("OAuth configuration error: {}", e)))?;

    let access_token = exchange_x_code_for_token(&config, &code)
        .await
        .map_err(|e| {
            let error_msg = e.to_string();
            AppError::validation(&format!("Failed to connect your X account: {}", error_msg))
        })?;

    // Get X user ID
    let x_user_id = get_x_user_id(&access_token)
        .await
        .map_err(|e| {
            let error_msg = e.to_string();
            AppError::validation(&format!("Failed to get your X account information: {}", error_msg))
        })?;

    // Create channel with credentials
    let now = timestamp::now();
    let channel_id = format!("channel_{}", now);

    let channel = Channel {
        id: channel_id.clone(),
        user_id: context.user_id.clone(),
        name: channel_name.to_string(),
        channel_type: ChannelType::X,
        created_at: now,
        updated_at: now,
    };

    channels::create_channel(&context.state.pool, channel, access_token, x_user_id).await?;

    Ok(Redirect::to("/admin/channels/manage"))
}

/// Initiate Mastodon OAuth flow
pub async fn mastodon_oauth_initiate(
    context: HandlerContext,
    Query(params): Query<OAuthState>,
) -> Result<impl IntoResponse, AppError> {
    let config = MastodonOAuthConfig::from_env()
        .map_err(|e| {
            error!("Mastodon OAuth config error: {}", e);
            AppError::internal(&format!("OAuth configuration error: {}. Please ensure MASTODON_INSTANCE_URL, MASTODON_CLIENT_ID, MASTODON_CLIENT_SECRET, and MASTODON_REDIRECT_URI are set.", e))
        })?;

    info!("Initiating Mastodon OAuth with instance: {}", config.instance_url);
    info!("Using Mastodon Client ID: {}", config.client_id);

    // Encode state as JSON and base64
    let state_data = serde_json::json!({
        "user_id": context.user_id,
        "channel_name": params.channel_name,
    });
    let state_json = serde_json::to_string(&state_data)
        .map_err(|e| AppError::internal(&format!("Failed to encode state: {}", e)))?;
    let state = base64::engine::general_purpose::STANDARD.encode(state_json);

    let auth_url = generate_mastodon_auth_url(&config, &state)
        .map_err(|e| {
            error!("Failed to generate Mastodon OAuth URL: {}", e);
            AppError::internal(&format!("Failed to generate OAuth URL: {}", e))
        })?;
    
    info!("Redirecting to Mastodon OAuth URL");
    Ok(Redirect::to(&auth_url))
}

/// Handle Mastodon OAuth callback
pub async fn mastodon_oauth_callback(
    context: HandlerContext,
    Query(params): Query<OAuthCallback>,
) -> Result<impl IntoResponse, AppError> {
    // Check for OAuth errors
    if let Some(error) = params.error {
        error!("Mastodon OAuth error: {} - {:?}", error, params.error_reason);
        return Err(AppError::validation(&format!(
            "OAuth authorization failed: {}",
            error
        )));
    }

    // Get code and state
    let code = params.code.ok_or_else(|| AppError::validation("Missing authorization code"))?;
    let state = params.state.ok_or_else(|| AppError::validation("Missing state parameter"))?;

    // Decode state
    let state_json = base64::engine::general_purpose::STANDARD.decode(&state)
        .map_err(|e| AppError::validation(&format!("Invalid state parameter: {}", e)))?;
    let state_data: serde_json::Value = serde_json::from_slice(&state_json)
        .map_err(|e| AppError::validation(&format!("Invalid state data: {}", e)))?;

    let user_id = state_data["user_id"]
        .as_str()
        .ok_or_else(|| AppError::validation("Invalid state: missing user_id"))?;
    let channel_name = state_data["channel_name"]
        .as_str()
        .ok_or_else(|| AppError::validation("Invalid state: missing channel_name"))?;

    // Verify user_id matches the authenticated user
    if user_id != context.user_id {
        return Err(AppError::unauthorized());
    }

    // Exchange code for access token
    let config = MastodonOAuthConfig::from_env()
        .map_err(|e| AppError::internal(&format!("OAuth configuration error: {}", e)))?;

    let access_token = exchange_mastodon_code_for_token(&config, &code)
        .await
        .map_err(|e| {
            let error_msg = e.to_string();
            AppError::validation(&format!("Failed to connect your Mastodon account: {}", error_msg))
        })?;

    // Get Mastodon account info
    let (mastodon_user_id, mastodon_acct) = get_mastodon_account(&config.instance_url, &access_token)
        .await
        .map_err(|e| {
            let error_msg = e.to_string();
            AppError::validation(&format!("Failed to get your Mastodon account information: {}", error_msg))
        })?;

    // Create channel with credentials
    let now = timestamp::now();
    let channel_id = format!("channel_{}", now);

    let channel = Channel {
        id: channel_id.clone(),
        user_id: context.user_id.clone(),
        name: format!("{} (@{})", channel_name, mastodon_acct),
        channel_type: ChannelType::Mastodon,
        created_at: now,
        updated_at: now,
    };

    // Store instance_url in config_data
    let config_data = serde_json::json!({
        "instance_url": config.instance_url,
        "account": mastodon_acct,
    });

    channels::create_channel_with_config(
        &context.state.pool,
        channel,
        access_token,
        mastodon_user_id,
        Some(config_data),
    ).await?;

    Ok(Redirect::to("/admin/channels/manage"))
}

#[derive(Deserialize)]
pub struct BlueskyAuthForm {
    channel_name: String,
    handle: String,
    app_password: String,
}

/// Handle Bluesky authentication (app password-based, not OAuth)
pub async fn bluesky_auth(
    context: HandlerContext,
    Form(form): Form<BlueskyAuthForm>,
) -> Result<impl IntoResponse, AppError> {
    // Authenticate with Bluesky using handle and app password
    let session = bluesky_authenticate(&form.handle, &form.app_password)
        .await
        .map_err(|e| {
            let error_msg = e.to_string();
            AppError::validation(&format!("Failed to authenticate with Bluesky: {}", error_msg))
        })?;

    // Create channel with credentials
    let now = timestamp::now();
    let channel_id = format!("channel_{}", now);

    let channel = Channel {
        id: channel_id.clone(),
        user_id: context.user_id.clone(),
        name: format!("{} (@{})", form.channel_name, session.handle),
        channel_type: ChannelType::Bluesky,
        created_at: now,
        updated_at: now,
    };

    // Store DID and handle in config_data
    let config_data = serde_json::json!({
        "handle": session.handle,
        "did": session.did,
    });

    // Store access_jwt in access_token and did in user_id field
    channels::create_channel_with_config(
        &context.state.pool,
        channel,
        session.access_jwt,
        session.did,
        Some(config_data),
    ).await?;

    Ok(Redirect::to("/admin/channels/manage"))
}

