use anyhow::Result;
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashMap;
use tracing::{info, warn};

// Threads OAuth endpoints (uses Instagram OAuth infrastructure)
const THREADS_OAUTH_BASE: &str = "https://www.instagram.com/oauth/authorize";
const THREADS_TOKEN_EXCHANGE: &str = "https://api.instagram.com/oauth/access_token";
const THREADS_GRAPH_API: &str = "https://graph.threads.net/v1.0";

#[derive(Debug, Clone)]
pub struct ThreadsOAuthConfig {
    pub app_id: String,
    pub app_secret: String,
    pub redirect_uri: String,
}

impl ThreadsOAuthConfig {
    pub fn from_env() -> Result<Self> {
        // Threads uses the same app credentials as Instagram
        let app_id = std::env::var("THREADS_APP_ID")
            .or_else(|_| std::env::var("INSTAGRAM_APP_ID"))
            .map_err(|_| anyhow::anyhow!(
                "THREADS_APP_ID or INSTAGRAM_APP_ID environment variable not set.\n\n\
                To get your Threads App ID:\n\
                1. Go to https://developers.facebook.com/apps\n\
                2. Select your app\n\
                3. Go to: Threads > API setup\n\
                4. Copy the 'App ID'"
            ))?;
        let app_secret = std::env::var("THREADS_APP_SECRET")
            .or_else(|_| std::env::var("INSTAGRAM_APP_SECRET"))
            .map_err(|_| anyhow::anyhow!(
                "THREADS_APP_SECRET or INSTAGRAM_APP_SECRET environment variable not set.\n\n\
                To get your Threads App Secret:\n\
                1. Go to https://developers.facebook.com/apps\n\
                2. Select your app\n\
                3. Go to: Threads > API setup\n\
                4. Copy the 'App Secret'"
            ))?;
        let mut redirect_uri = std::env::var("THREADS_REDIRECT_URI")
            .map_err(|_| anyhow::anyhow!("THREADS_REDIRECT_URI environment variable not set"))?;

        // Normalize redirect_uri
        let redirect_uri_trimmed = redirect_uri.trim();
        if !redirect_uri_trimmed.starts_with("http://") && !redirect_uri_trimmed.starts_with("https://") {
            if redirect_uri_trimmed.contains(':') && !redirect_uri_trimmed.contains('/') {
                redirect_uri = format!("http://{}", redirect_uri_trimmed);
            } else {
                return Err(anyhow::anyhow!(
                    "THREADS_REDIRECT_URI must be a full URL starting with http:// or https://. \
                    Current value: '{}'. \
                    Example: http://localhost:3000/admin/channels/threads/oauth/callback",
                    redirect_uri_trimmed
                ));
            }
        }

        // Ensure it includes the full path
        if !redirect_uri.ends_with("/admin/channels/threads/oauth/callback") {
            let base = redirect_uri.trim_end_matches('/');
            if base.contains("://") && !base.contains("/admin") {
                redirect_uri = format!("{}/admin/channels/threads/oauth/callback", base);
                warn!("Auto-completed redirect URI to: {}", redirect_uri);
            } else if !redirect_uri.contains("/admin/channels/threads/oauth/callback") {
                return Err(anyhow::anyhow!(
                    "THREADS_REDIRECT_URI must include the full callback path. \
                    Current value: '{}'. \
                    Expected format: http://localhost:3000/admin/channels/threads/oauth/callback",
                    redirect_uri
                ));
            }
        }
        
        info!("Using Threads redirect URI: {}", redirect_uri);

        Ok(Self {
            app_id,
            app_secret,
            redirect_uri,
        })
    }
}

/// Generate the OAuth authorization URL for Threads
/// Uses Instagram OAuth infrastructure with Threads-specific scopes
pub fn generate_auth_url(config: &ThreadsOAuthConfig, state: &str) -> Result<String> {
    if config.redirect_uri.is_empty() {
        return Err(anyhow::anyhow!("Redirect URI is empty. Please set THREADS_REDIRECT_URI environment variable."));
    }

    // Required scopes for Threads API:
    // - threads_basic: Basic access to Threads account
    // - threads_content_publish: Ability to publish content
    let scopes = "threads_basic,threads_content_publish";
    
    let mut query_parts = Vec::new();
    query_parts.push(format!("client_id={}", urlencoding::encode(&config.app_id)));
    query_parts.push(format!("redirect_uri={}", urlencoding::encode(&config.redirect_uri)));
    query_parts.push(format!("scope={}", urlencoding::encode(scopes)));
    query_parts.push(format!("response_type={}", urlencoding::encode("code")));
    query_parts.push(format!("state={}", urlencoding::encode(state)));

    let query_string = query_parts.join("&");
    let auth_url = format!("{}?{}", THREADS_OAUTH_BASE, query_string);
    
    info!("Generated Threads OAuth URL with redirect_uri: {}", config.redirect_uri);
    
    Ok(auth_url)
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
    #[allow(dead_code)]
    token_type: Option<String>,
    expires_in: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct ThreadsTokenData {
    access_token: String,
    user_id: String, // Threads user ID
}

#[derive(Debug, Deserialize)]
struct ThreadsTokenResponse {
    data: Vec<ThreadsTokenData>,
}

/// Exchange OAuth code for access token
pub async fn exchange_code_for_token(
    config: &ThreadsOAuthConfig,
    code: &str,
) -> Result<String> {
    let client = Client::new();
    
    // Step 1: Exchange code for short-lived access token
    let mut form = HashMap::new();
    form.insert("client_id", config.app_id.as_str());
    form.insert("client_secret", config.app_secret.as_str());
    form.insert("grant_type", "authorization_code");
    form.insert("redirect_uri", config.redirect_uri.as_str());
    form.insert("code", code);

    let response = client
        .post(THREADS_TOKEN_EXCHANGE)
        .form(&form)
        .send()
        .await?;

    let status = response.status();
    if !status.is_success() {
        let error_text = response.text().await?;
        warn!("Token exchange failed: {} - Status: {}", error_text, status);
        return Err(anyhow::anyhow!("Failed to exchange code for token: {}", error_text));
    }

    let token_response: ThreadsTokenResponse = response.json().await?;
    let token_data = token_response.data.first()
        .ok_or_else(|| anyhow::anyhow!("No token data in response"))?;
    let short_lived_token = token_data.access_token.clone();
    let threads_user_id = token_data.user_id.clone();
    
    info!("Obtained short-lived token for Threads user ID: {}", threads_user_id);
    
    // Step 2: Exchange short-lived token for long-lived token (60 days)
    // Threads uses the same token exchange as Instagram
    let long_lived_url = "https://graph.instagram.com/access_token";
    let mut long_lived_params = HashMap::new();
    long_lived_params.insert("grant_type", "ig_exchange_token");
    long_lived_params.insert("client_secret", config.app_secret.as_str());
    long_lived_params.insert("access_token", &short_lived_token);
    
    let long_lived_response = client
        .get(long_lived_url)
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

/// Get the Threads user ID from the access token
pub async fn get_threads_user_id(access_token: &str) -> Result<String> {
    let client = Client::new();

    // Get Threads account info
    let account_url = format!("{}/me", THREADS_GRAPH_API);
    let account_response = client
        .get(&account_url)
        .bearer_auth(access_token)
        .query(&[("fields", "id")])
        .send()
        .await?;

    if !account_response.status().is_success() {
        let error_text = account_response.text().await?;
        warn!("Failed to get Threads account: {}", error_text);
        return Err(anyhow::anyhow!(
            "Failed to get your Threads account information. Please ensure you've granted the necessary permissions and your account is linked to Instagram."
        ));
    }

    #[derive(Debug, Deserialize)]
    struct ThreadsAccount {
        id: String,
    }

    let account: ThreadsAccount = account_response.json().await?;
    info!("Threads User ID: {}", account.id);
    
    Ok(account.id)
}

