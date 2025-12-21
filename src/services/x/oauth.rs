use anyhow::Result;
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashMap;
use tracing::{info, warn};

// X (Twitter) OAuth 2.0 endpoints
const X_OAUTH_BASE: &str = "https://twitter.com/i/oauth2/authorize";
const X_TOKEN_EXCHANGE: &str = "https://api.twitter.com/2/oauth2/token";

#[derive(Debug, Clone)]
pub struct XOAuthConfig {
    pub client_id: String,
    pub client_secret: String,
    pub redirect_uri: String,
}

impl XOAuthConfig {
    pub fn from_env() -> Result<Self> {
        let client_id = std::env::var("X_CLIENT_ID")
            .map_err(|_| anyhow::anyhow!(
                "X_CLIENT_ID environment variable not set.\n\n\
                To get your X Client ID:\n\
                1. Go to https://developer.twitter.com/en/portal/dashboard\n\
                2. Select your app\n\
                3. Go to: Keys and tokens\n\
                4. Copy the 'Client ID'"
            ))?;
        let client_secret = std::env::var("X_CLIENT_SECRET")
            .map_err(|_| anyhow::anyhow!(
                "X_CLIENT_SECRET environment variable not set.\n\n\
                To get your X Client Secret:\n\
                1. Go to https://developer.twitter.com/en/portal/dashboard\n\
                2. Select your app\n\
                3. Go to: Keys and tokens\n\
                4. Copy the 'Client Secret'"
            ))?;
        let mut redirect_uri = std::env::var("X_REDIRECT_URI")
            .map_err(|_| anyhow::anyhow!("X_REDIRECT_URI environment variable not set"))?;

        // Normalize redirect_uri
        let redirect_uri_trimmed = redirect_uri.trim();
        if !redirect_uri_trimmed.starts_with("http://") && !redirect_uri_trimmed.starts_with("https://") {
            if redirect_uri_trimmed.contains(':') && !redirect_uri_trimmed.contains('/') {
                redirect_uri = format!("http://{}", redirect_uri_trimmed);
            } else {
                return Err(anyhow::anyhow!(
                    "X_REDIRECT_URI must be a full URL starting with http:// or https://. \
                    Current value: '{}'. \
                    Example: http://localhost:3000/admin/channels/x/oauth/callback",
                    redirect_uri_trimmed
                ));
            }
        }

        // Ensure it includes the full path
        if !redirect_uri.ends_with("/admin/channels/x/oauth/callback") {
            let base = redirect_uri.trim_end_matches('/');
            if base.contains("://") && !base.contains("/admin") {
                redirect_uri = format!("{}/admin/channels/x/oauth/callback", base);
                warn!("Auto-completed redirect URI to: {}", redirect_uri);
            } else if !redirect_uri.contains("/admin/channels/x/oauth/callback") {
                return Err(anyhow::anyhow!(
                    "X_REDIRECT_URI must include the full callback path. \
                    Current value: '{}'. \
                    Expected format: http://localhost:3000/admin/channels/x/oauth/callback",
                    redirect_uri
                ));
            }
        }
        
        info!("Using X redirect URI: {}", redirect_uri);

        Ok(Self {
            client_id,
            client_secret,
            redirect_uri,
        })
    }
}

/// Generate the OAuth authorization URL for X (Twitter)
/// Uses OAuth 2.0 with scopes for reading and writing tweets
pub fn generate_auth_url(config: &XOAuthConfig, state: &str) -> Result<String> {
    if config.redirect_uri.is_empty() {
        return Err(anyhow::anyhow!("Redirect URI is empty. Please set X_REDIRECT_URI environment variable."));
    }

    // Required scopes for X API:
    // - tweet.read: Read tweets
    // - tweet.write: Write tweets
    // - users.read: Read user information
    let scopes = "tweet.read tweet.write users.read offline.access";
    
    let mut query_parts = Vec::new();
    query_parts.push("response_type=code".to_string());
    query_parts.push(format!("client_id={}", urlencoding::encode(&config.client_id)));
    query_parts.push(format!("redirect_uri={}", urlencoding::encode(&config.redirect_uri)));
    query_parts.push(format!("scope={}", urlencoding::encode(scopes)));
    query_parts.push(format!("state={}", urlencoding::encode(state)));
    query_parts.push("code_challenge_method=plain".to_string()); // Simplified for now, should use PKCE
    query_parts.push("code_challenge=challenge".to_string()); // Simplified for now

    let query_string = query_parts.join("&");
    let auth_url = format!("{}?{}", X_OAUTH_BASE, query_string);
    
    info!("Generated X OAuth URL with redirect_uri: {}", config.redirect_uri);
    
    Ok(auth_url)
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
    #[allow(dead_code)]
    token_type: Option<String>,
    expires_in: Option<u64>,
    #[allow(dead_code)]
    refresh_token: Option<String>,
    #[allow(dead_code)]
    scope: Option<String>,
}

/// Exchange OAuth code for access token
pub async fn exchange_code_for_token(
    config: &XOAuthConfig,
    code: &str,
) -> Result<String> {
    let client = Client::new();
    
    // Exchange code for access token
    let mut params = HashMap::new();
    params.insert("code", code);
    params.insert("grant_type", "authorization_code");
    params.insert("client_id", &config.client_id);
    params.insert("redirect_uri", &config.redirect_uri);
    params.insert("code_verifier", "challenge"); // Simplified, should match code_challenge

    let response = client
        .post(X_TOKEN_EXCHANGE)
        .basic_auth(&config.client_id, Some(&config.client_secret))
        .form(&params)
        .send()
        .await?;

    let status = response.status();
    if !status.is_success() {
        let error_text = response.text().await?;
        warn!("Token exchange failed: {} - Status: {}", error_text, status);
        return Err(anyhow::anyhow!("Failed to exchange code for token: {}", error_text));
    }

    let token_response: TokenResponse = response.json().await?;
    let access_token = token_response.access_token;
    
    info!("Obtained X access token (expires in {:?} seconds)", token_response.expires_in);
    
    Ok(access_token)
}

/// Get the X user ID from the access token
pub async fn get_x_user_id(access_token: &str) -> Result<String> {
    let client = Client::new();

    // Get user info
    let user_url = "https://api.twitter.com/2/users/me";
    let user_response = client
        .get(user_url)
        .bearer_auth(access_token)
        .query(&[("user.fields", "id,username")])
        .send()
        .await?;

    if !user_response.status().is_success() {
        let error_text = user_response.text().await?;
        warn!("Failed to get X user: {}", error_text);
        return Err(anyhow::anyhow!(
            "Failed to get your X account information. Please ensure you've granted the necessary permissions."
        ));
    }

    #[derive(Debug, Deserialize)]
    struct XUserResponse {
        data: XUser,
    }

    #[derive(Debug, Deserialize)]
    struct XUser {
        id: String,
        username: Option<String>,
    }

    let user: XUserResponse = user_response.json().await?;
    info!("X User ID: {} (username: {:?})", user.data.id, user.data.username);
    
    Ok(user.data.id)
}

