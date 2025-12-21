use anyhow::Result;
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashMap;
use tracing::{info, warn};

#[derive(Debug, Clone)]
pub struct MastodonOAuthConfig {
    pub instance_url: String,
    pub client_id: String,
    pub client_secret: String,
    pub redirect_uri: String,
}

impl MastodonOAuthConfig {
    pub fn from_env() -> Result<Self> {
        let instance_url = std::env::var("MASTODON_INSTANCE_URL")
            .map_err(|_| anyhow::anyhow!(
                "MASTODON_INSTANCE_URL environment variable not set.\n\n\
                Example: https://mastodon.social"
            ))?;
        let client_id = std::env::var("MASTODON_CLIENT_ID")
            .map_err(|_| anyhow::anyhow!(
                "MASTODON_CLIENT_ID environment variable not set.\n\n\
                Register your app at {}/api/v1/apps",
                instance_url
            ))?;
        let client_secret = std::env::var("MASTODON_CLIENT_SECRET")
            .map_err(|_| anyhow::anyhow!(
                "MASTODON_CLIENT_SECRET environment variable not set."
            ))?;
        let mut redirect_uri = std::env::var("MASTODON_REDIRECT_URI")
            .map_err(|_| anyhow::anyhow!("MASTODON_REDIRECT_URI environment variable not set"))?;

        // Normalize redirect_uri
        let redirect_uri_trimmed = redirect_uri.trim();
        if !redirect_uri_trimmed.starts_with("http://") && !redirect_uri_trimmed.starts_with("https://") {
            if redirect_uri_trimmed.contains(':') && !redirect_uri_trimmed.contains('/') {
                redirect_uri = format!("http://{}", redirect_uri_trimmed);
            } else {
                return Err(anyhow::anyhow!(
                    "MASTODON_REDIRECT_URI must be a full URL starting with http:// or https://. \
                    Current value: '{}'. \
                    Example: http://localhost:3000/admin/channels/mastodon/oauth/callback",
                    redirect_uri_trimmed
                ));
            }
        }

        // Ensure it includes the full path
        if !redirect_uri.ends_with("/admin/channels/mastodon/oauth/callback") {
            let base = redirect_uri.trim_end_matches('/');
            if base.contains("://") && !base.contains("/admin") {
                redirect_uri = format!("{}/admin/channels/mastodon/oauth/callback", base);
                warn!("Auto-completed redirect URI to: {}", redirect_uri);
            } else if !redirect_uri.contains("/admin/channels/mastodon/oauth/callback") {
                return Err(anyhow::anyhow!(
                    "MASTODON_REDIRECT_URI must include the full callback path. \
                    Current value: '{}'. \
                    Expected format: http://localhost:3000/admin/channels/mastodon/oauth/callback",
                    redirect_uri
                ));
            }
        }
        
        info!("Using Mastodon instance: {}", instance_url);
        info!("Using Mastodon redirect URI: {}", redirect_uri);

        Ok(Self {
            instance_url: instance_url.trim_end_matches('/').to_string(),
            client_id,
            client_secret,
            redirect_uri,
        })
    }
}

/// Generate the OAuth authorization URL for Mastodon
/// Mastodon uses OAuth 2.0 with instance-specific endpoints
pub fn generate_auth_url(config: &MastodonOAuthConfig, state: &str) -> Result<String> {
    if config.redirect_uri.is_empty() {
        return Err(anyhow::anyhow!("Redirect URI is empty. Please set MASTODON_REDIRECT_URI environment variable."));
    }

    // Mastodon OAuth scopes: read and write
    let scopes = "read write";
    
    let mut query_parts = Vec::new();
    query_parts.push("response_type=code".to_string());
    query_parts.push(format!("client_id={}", urlencoding::encode(&config.client_id)));
    query_parts.push(format!("redirect_uri={}", urlencoding::encode(&config.redirect_uri)));
    query_parts.push(format!("scope={}", urlencoding::encode(scopes)));
    query_parts.push(format!("state={}", urlencoding::encode(state)));

    let query_string = query_parts.join("&");
    let auth_url = format!("{}/oauth/authorize?{}", config.instance_url, query_string);
    
    info!("Generated Mastodon OAuth URL: {}", auth_url);
    
    Ok(auth_url)
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
    #[allow(dead_code)]
    token_type: Option<String>,
    #[allow(dead_code)]
    scope: Option<String>,
    #[allow(dead_code)]
    created_at: Option<u64>,
}

/// Exchange OAuth code for access token
pub async fn exchange_code_for_token(
    config: &MastodonOAuthConfig,
    code: &str,
) -> Result<String> {
    let client = Client::new();
    
    // Exchange code for access token
    let mut params = HashMap::new();
    params.insert("grant_type", "authorization_code");
    params.insert("code", code);
    params.insert("client_id", &config.client_id);
    params.insert("client_secret", &config.client_secret);
    params.insert("redirect_uri", &config.redirect_uri);

    let token_url = format!("{}/oauth/token", config.instance_url);
    let response = client
        .post(&token_url)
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
    
    info!("Obtained Mastodon access token");
    
    Ok(access_token)
}

/// Get the Mastodon user account info
pub async fn get_mastodon_account(instance_url: &str, access_token: &str) -> Result<(String, String), anyhow::Error> {
    let client = Client::new();

    // Get account info
    let account_url = format!("{}/api/v1/accounts/verify_credentials", instance_url.trim_end_matches('/'));
    let account_response = client
        .get(&account_url)
        .bearer_auth(access_token)
        .send()
        .await?;

    if !account_response.status().is_success() {
        let error_text = account_response.text().await?;
        warn!("Failed to get Mastodon account: {}", error_text);
        return Err(anyhow::anyhow!(
            "Failed to get your Mastodon account information. Please ensure you've granted the necessary permissions."
        ));
    }

    #[derive(Debug, Deserialize)]
    struct MastodonAccount {
        id: String,
        #[allow(dead_code)]
        username: String,
        acct: String, // Full account handle (username@instance)
    }

    let account: MastodonAccount = account_response.json().await?;
    info!("Mastodon Account ID: {} (@{})", account.id, account.acct);
    
    Ok((account.id, account.acct))
}

