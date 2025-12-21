use anyhow::Result;
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashMap;
use tracing::{info, warn};
use crate::services::facebook::types::{FacebookPage, PagesResponse};

// Facebook OAuth endpoints
const FACEBOOK_OAUTH_BASE: &str = "https://www.facebook.com/v18.0/dialog/oauth";
const FACEBOOK_TOKEN_EXCHANGE: &str = "https://graph.facebook.com/v18.0/oauth/access_token";
const FACEBOOK_GRAPH_API: &str = "https://graph.facebook.com/v18.0";

#[derive(Debug, Clone)]
pub struct FacebookOAuthConfig {
    pub app_id: String,
    pub app_secret: String,
    pub redirect_uri: String,
}

impl FacebookOAuthConfig {
    pub fn from_env() -> Result<Self> {
        let app_id = std::env::var("FACEBOOK_APP_ID")
            .map_err(|_| anyhow::anyhow!(
                "FACEBOOK_APP_ID environment variable not set.\n\n\
                To get your Facebook App ID:\n\
                1. Go to https://developers.facebook.com/apps\n\
                2. Select your app\n\
                3. Copy the 'App ID'"
            ))?;
        let app_secret = std::env::var("FACEBOOK_APP_SECRET")
            .map_err(|_| anyhow::anyhow!(
                "FACEBOOK_APP_SECRET environment variable not set.\n\n\
                To get your Facebook App Secret:\n\
                1. Go to https://developers.facebook.com/apps\n\
                2. Select your app\n\
                3. Go to Settings > Basic\n\
                4. Copy the 'App Secret'"
            ))?;
        let mut redirect_uri = std::env::var("FACEBOOK_REDIRECT_URI")
            .map_err(|_| anyhow::anyhow!("FACEBOOK_REDIRECT_URI environment variable not set"))?;

        // Normalize redirect_uri
        let redirect_uri_trimmed = redirect_uri.trim();
        if !redirect_uri_trimmed.starts_with("http://") && !redirect_uri_trimmed.starts_with("https://") {
            if redirect_uri_trimmed.contains(':') && !redirect_uri_trimmed.contains('/') {
                redirect_uri = format!("http://{}", redirect_uri_trimmed);
            } else {
                return Err(anyhow::anyhow!(
                    "FACEBOOK_REDIRECT_URI must be a full URL starting with http:// or https://. \
                    Current value: '{}'. \
                    Example: http://localhost:3000/admin/channels/facebook/oauth/callback",
                    redirect_uri_trimmed
                ));
            }
        }

        // Ensure it includes the full path
        if !redirect_uri.ends_with("/admin/channels/facebook/oauth/callback") {
            let base = redirect_uri.trim_end_matches('/');
            if base.contains("://") && !base.contains("/admin") {
                redirect_uri = format!("{}/admin/channels/facebook/oauth/callback", base);
                warn!("Auto-completed redirect URI to: {}", redirect_uri);
            } else if !redirect_uri.contains("/admin/channels/facebook/oauth/callback") {
                return Err(anyhow::anyhow!(
                    "FACEBOOK_REDIRECT_URI must include the full callback path. \
                    Current value: '{}'. \
                    Expected format: http://localhost:3000/admin/channels/facebook/oauth/callback",
                    redirect_uri
                ));
            }
        }
        
        info!("Using Facebook redirect URI: {}", redirect_uri);

        Ok(Self {
            app_id,
            app_secret,
            redirect_uri,
        })
    }
}

/// Generate the OAuth authorization URL for Facebook
/// Requires pages_manage_posts and pages_read_engagement permissions
pub fn generate_auth_url(config: &FacebookOAuthConfig, state: &str) -> Result<String> {
    if config.redirect_uri.is_empty() {
        return Err(anyhow::anyhow!("Redirect URI is empty. Please set FACEBOOK_REDIRECT_URI environment variable."));
    }

    // Required scopes for Facebook Page posting:
    // - pages_manage_posts: Ability to publish posts to pages
    // - pages_read_engagement: Ability to read page engagement data
    // - pages_show_list: Ability to see list of pages user manages
    let scopes = "pages_manage_posts,pages_read_engagement,pages_show_list";
    
    let mut query_parts = Vec::new();
    query_parts.push(format!("client_id={}", urlencoding::encode(&config.app_id)));
    query_parts.push(format!("redirect_uri={}", urlencoding::encode(&config.redirect_uri)));
    query_parts.push(format!("scope={}", urlencoding::encode(scopes)));
    query_parts.push(format!("response_type={}", urlencoding::encode("code")));
    query_parts.push(format!("state={}", urlencoding::encode(state)));

    let query_string = query_parts.join("&");
    let auth_url = format!("{}?{}", FACEBOOK_OAUTH_BASE, query_string);
    
    info!("Generated Facebook OAuth URL with redirect_uri: {}", config.redirect_uri);
    
    Ok(auth_url)
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
    #[allow(dead_code)]
    token_type: Option<String>,
    expires_in: Option<u64>,
}

/// Exchange OAuth code for access token
pub async fn exchange_code_for_token(
    config: &FacebookOAuthConfig,
    code: &str,
) -> Result<String> {
    let client = Client::new();
    
    // Exchange code for short-lived access token
    let mut params = HashMap::new();
    params.insert("client_id", config.app_id.as_str());
    params.insert("client_secret", config.app_secret.as_str());
    params.insert("redirect_uri", config.redirect_uri.as_str());
    params.insert("code", code);

    let response = client
        .get(FACEBOOK_TOKEN_EXCHANGE)
        .query(&params)
        .send()
        .await?;

    let status = response.status();
    if !status.is_success() {
        let error_text = response.text().await?;
        warn!("Token exchange failed: {} - Status: {}", error_text, status);
        return Err(anyhow::anyhow!("Failed to exchange code for token: {}", error_text));
    }

    let token_response: TokenResponse = response.json().await?;
    let short_lived_token = token_response.access_token;
    
    info!("Obtained short-lived Facebook access token");
    
    // Exchange short-lived token for long-lived token (60 days)
    let long_lived_url = format!("{}/oauth/access_token", FACEBOOK_GRAPH_API);
    let mut long_lived_params = HashMap::new();
    long_lived_params.insert("grant_type", "fb_exchange_token");
    long_lived_params.insert("client_id", config.app_id.as_str());
    long_lived_params.insert("client_secret", config.app_secret.as_str());
    long_lived_params.insert("fb_exchange_token", &short_lived_token);
    
    let long_lived_response = client
        .get(&long_lived_url)
        .query(&long_lived_params)
        .send()
        .await?;
    
    if long_lived_response.status().is_success() {
        let long_lived_token_response: TokenResponse = long_lived_response.json().await?;
        info!("Successfully obtained long-lived access token (expires in {:?} seconds)", long_lived_token_response.expires_in);
        Ok(long_lived_token_response.access_token)
    } else {
        // Fall back to short-lived token if long-lived exchange fails
        warn!("Could not exchange for long-lived token, using short-lived token");
        Ok(short_lived_token)
    }
}

/// Get the user's Facebook Pages that they manage
pub async fn get_user_pages(access_token: &str) -> Result<Vec<FacebookPage>> {
    let client = Client::new();
    
    // Get pages the user manages
    let pages_url = format!("{}/me/accounts", FACEBOOK_GRAPH_API);
    let pages_response = client
        .get(&pages_url)
        .bearer_auth(access_token)
        .query(&[("fields", "id,name,access_token")])
        .send()
        .await?;

    if !pages_response.status().is_success() {
        let error_text = pages_response.text().await?;
        warn!("Failed to get Facebook pages: {}", error_text);
        return Err(anyhow::anyhow!(
            "Failed to get your Facebook pages. Please ensure you've granted the necessary permissions."
        ));
    }

    let pages: PagesResponse = pages_response.json().await?;
    info!("Found {} Facebook pages", pages.data.len());
    
    Ok(pages.data)
}

