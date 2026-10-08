use anyhow::Result;
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashMap;
use tracing::{info, warn};

// Instagram Business Login endpoints (Instagram native OAuth)
const INSTAGRAM_OAUTH_BASE: &str = "https://www.instagram.com/oauth/authorize";
const INSTAGRAM_TOKEN_EXCHANGE: &str = "https://api.instagram.com/oauth/access_token";
const INSTAGRAM_GRAPH_API: &str = "https://graph.instagram.com";

#[derive(Debug, Clone)]
pub struct InstagramOAuthConfig {
    pub app_id: String,
    pub app_secret: String,
    pub redirect_uri: String,
}

impl InstagramOAuthConfig {
    pub fn from_env() -> Result<Self> {
        let app_id = std::env::var("INSTAGRAM_APP_ID")
            .map_err(|_| anyhow::anyhow!(
                "INSTAGRAM_APP_ID environment variable not set.\n\n\
                To get your Instagram App ID:\n\
                1. Go to https://developers.facebook.com/apps\n\
                2. Select your app\n\
                3. Go to: Instagram > API setup with Instagram login > Set up Instagram business login\n\
                4. Copy the 'Instagram App ID' (this is different from your Facebook App ID)"
            ))?;
        let app_secret = std::env::var("INSTAGRAM_APP_SECRET")
            .map_err(|_| anyhow::anyhow!(
                "INSTAGRAM_APP_SECRET environment variable not set.\n\n\
                To get your Instagram App Secret:\n\
                1. Go to https://developers.facebook.com/apps\n\
                2. Select your app\n\
                3. Go to: Instagram > API setup with Instagram login > Set up Instagram business login\n\
                4. Copy the 'Instagram App Secret' (this is different from your Facebook App Secret)"
            ))?;
        let mut redirect_uri = std::env::var("INSTAGRAM_REDIRECT_URI")
            .map_err(|_| anyhow::anyhow!("INSTAGRAM_REDIRECT_URI environment variable not set"))?
            .trim()
            .to_string();

        // Validate redirect_uri is not empty
        if redirect_uri.is_empty() {
            return Err(anyhow::anyhow!("INSTAGRAM_REDIRECT_URI is set but empty"));
        }

        // Normalize redirect_uri - if it doesn't start with http:// or https://, add http://
        let redirect_uri_trimmed = redirect_uri.trim();
        if !redirect_uri_trimmed.starts_with("http://") && !redirect_uri_trimmed.starts_with("https://") {
            // If it's just a hostname:port, add http://
            if redirect_uri_trimmed.contains(':') && !redirect_uri_trimmed.contains('/') {
                redirect_uri = format!("http://{}", redirect_uri_trimmed);
            } else {
                return Err(anyhow::anyhow!(
                    "INSTAGRAM_REDIRECT_URI must be a full URL starting with http:// or https://. \
                    Current value: '{}'. \
                    Example: http://localhost:3000/admin/channels/instagram/oauth/callback",
                    redirect_uri_trimmed
                ));
            }
        }

        // Ensure it includes the full path
        if !redirect_uri.ends_with("/admin/channels/instagram/oauth/callback") {
            // If it's just a base URL, append the callback path
            let base = redirect_uri.trim_end_matches('/');
            if base.contains("://") && !base.contains("/admin") {
                redirect_uri = format!("{}/admin/channels/instagram/oauth/callback", base);
                warn!("Auto-completed redirect URI to: {}", redirect_uri);
            } else if !redirect_uri.contains("/admin/channels/instagram/oauth/callback") {
                return Err(anyhow::anyhow!(
                    "INSTAGRAM_REDIRECT_URI must include the full callback path. \
                    Current value: '{}'. \
                    Expected format: http://localhost:3000/admin/channels/instagram/oauth/callback",
                    redirect_uri
                ));
            }
        }
        
        // Log the final redirect URI for debugging
        info!("Using redirect URI: {}", redirect_uri);

        Ok(Self {
            app_id,
            app_secret,
            redirect_uri,
        })
    }
}

/// Generate the OAuth authorization URL for Instagram Business Login
/// Uses Instagram's native OAuth flow (not Facebook OAuth)
/// See: https://developers.facebook.com/docs/instagram-platform/instagram-api-with-instagram-login/business-login
pub fn generate_auth_url(config: &InstagramOAuthConfig, state: &str) -> Result<String> {
    // Validate redirect_uri is not empty
    if config.redirect_uri.is_empty() {
        return Err(anyhow::anyhow!("Redirect URI is empty. Please set INSTAGRAM_REDIRECT_URI environment variable."));
    }

    // Required scopes for Instagram Business API with Instagram Login:
    // - instagram_business_basic: Basic access to Instagram account
    // - instagram_business_content_publish: Ability to publish content
    // Note: Old scope values (business_basic, business_content_publish) are deprecated as of Jan 27, 2025
    let scopes = "instagram_business_basic,instagram_business_content_publish";
    
    // Build query parameters - Instagram requires redirect_uri to be properly URL encoded
    let mut query_parts = Vec::new();
    query_parts.push(format!("client_id={}", urlencoding::encode(&config.app_id)));
    query_parts.push(format!("redirect_uri={}", urlencoding::encode(&config.redirect_uri)));
    query_parts.push(format!("scope={}", urlencoding::encode(scopes)));
    query_parts.push(format!("response_type={}", urlencoding::encode("code")));
    query_parts.push(format!("state={}", urlencoding::encode(state)));

    let query_string = query_parts.join("&");
    let auth_url = format!("{}?{}", INSTAGRAM_OAUTH_BASE, query_string);
    
    info!("Generated Instagram OAuth URL with redirect_uri: {}", config.redirect_uri);
    
    Ok(auth_url)
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
    #[allow(dead_code)]
    token_type: Option<String>,
    expires_in: Option<u64>,
}


/// Exchange OAuth code for access token using Instagram Business Login
/// See: https://developers.facebook.com/docs/instagram-platform/instagram-api-with-instagram-login/business-login
///
/// If `redirect_uri_override` is provided, it is used instead of config.redirect_uri. This
/// ensures we send exactly the URI the user was redirected to, matching Meta's expectation.
pub async fn exchange_code_for_token(
    config: &InstagramOAuthConfig,
    code: &str,
    redirect_uri_override: Option<&str>,
) -> Result<String> {
    let client = Client::new();
    let redirect_uri = redirect_uri_override.unwrap_or(&config.redirect_uri);

    // Step 1: Exchange code for short-lived access token
    // Instagram Business Login uses POST with form data
    let mut form = HashMap::new();
    form.insert("client_id", config.app_id.as_str());
    form.insert("client_secret", config.app_secret.as_str());
    form.insert("grant_type", "authorization_code");
    form.insert("redirect_uri", redirect_uri);
    form.insert("code", code);

    let response = client
        .post(INSTAGRAM_TOKEN_EXCHANGE)
        .form(&form)
        .send()
        .await?;

    let status = response.status();
    if !status.is_success() {
        let error_text = response.text().await?;
        warn!("Token exchange failed: {} - Status: {}", error_text, status);
        
        // Try to parse error details for better error messages
        if let Ok(error_json) = serde_json::from_str::<serde_json::Value>(&error_text) {
            if let Some(error_type) = error_json.get("error_type").and_then(|v| v.as_str()) {
                if error_type == "OAuthException" {
                    if let Some(error_msg) = error_json.get("error_message").and_then(|v| v.as_str()) {
                        if error_msg.contains("Invalid platform app") || error_msg.contains("Invalid app") {
                            return Err(anyhow::anyhow!(
                                "Invalid Instagram App ID. Please ensure:\n1. You're using your Instagram App ID (not Facebook App ID)\n2. Your app is configured for Instagram Business Login in Meta App Dashboard\n3. Go to: Instagram > API setup with Instagram login > Set up Instagram business login"
                            ));
                        }
                        if error_msg.contains("Invalid redirect_uri") || error_msg.contains("redirect_uri") {
                            return Err(anyhow::anyhow!(
                                "Invalid redirect URI. Please ensure:\n1. Your INSTAGRAM_REDIRECT_URI exactly matches what's in Meta App Dashboard\n2. Go to: Instagram > API setup with Instagram login > Set up Instagram business login > OAuth redirect URIs\n3. Current redirect URI sent: {}\n4. Make sure there are no trailing slashes or extra characters",
                                redirect_uri
                            ));
                        }
                        return Err(anyhow::anyhow!("OAuth error: {}", error_msg));
                    }
                }
            }
        }
        
        return Err(anyhow::anyhow!("Failed to connect your Instagram account. Error: {}", error_text));
    }

    // Handle both response formats: { "data": [{ ... }] } or flat { "access_token": "...", "user_id": "..." }
    let response_json: serde_json::Value = response.json().await?;
    let (short_lived_token, instagram_user_id) = if let Some(data_array) = response_json.get("data").and_then(|v| v.as_array()) {
        let token_data = data_array.first()
            .ok_or_else(|| anyhow::anyhow!("No token data in response"))?;
        let token = token_data.get("access_token")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing access_token in response"))?
            .to_string();
        let user_id = token_data.get("user_id")
            .and_then(|v| v.as_str().map(String::from).or_else(|| v.as_i64().map(|n| n.to_string())))
            .ok_or_else(|| anyhow::anyhow!("Missing user_id in response"))?;
        (token, user_id)
    } else if let Some(token) = response_json.get("access_token").and_then(|v| v.as_str()) {
        let user_id = response_json.get("user_id")
            .map(|v| {
                v.as_str()
                    .map(|s| s.to_string())
                    .or_else(|| v.as_i64().map(|n| n.to_string()))
                    .unwrap_or_default()
            })
            .unwrap_or_default();
        if user_id.is_empty() {
            return Err(anyhow::anyhow!("Missing user_id in token response"));
        }
        (token.to_string(), user_id)
    } else {
        return Err(anyhow::anyhow!(
            "Unexpected token response format. Expected 'data' array or flat access_token/user_id. Got: {}",
            serde_json::to_string(&response_json).unwrap_or_else(|_| "invalid json".into())
        ));
    };
    
    info!("Obtained short-lived token for Instagram user ID: {}", instagram_user_id);
    
    // Step 2: Exchange short-lived token for long-lived token (60 days)
    // Uses graph.instagram.com endpoint
    let long_lived_url = format!("{}/access_token", INSTAGRAM_GRAPH_API);
    let mut long_lived_params = HashMap::new();
    long_lived_params.insert("grant_type", "ig_exchange_token");
    long_lived_params.insert("client_secret", config.app_secret.as_str());
    long_lived_params.insert("access_token", &short_lived_token);
    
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

/// Get the Instagram Business Account ID from the access token
/// With Instagram Business Login, the token is already scoped to the Instagram account
/// We can get the account info directly from graph.instagram.com
pub async fn get_instagram_business_account_id(access_token: &str) -> Result<String> {
    let client = Client::new();

    // With Instagram Business Login, we can get the account info directly
    // The access token is already scoped to the Instagram Business account
    let account_url = format!("{}/me?fields=id,username", INSTAGRAM_GRAPH_API);
    let account_response = client
        .get(&account_url)
        .bearer_auth(access_token)
        .send()
        .await?;

    if !account_response.status().is_success() {
        let error_text = account_response.text().await?;
        warn!("Failed to get Instagram account: {}", error_text);
        return Err(anyhow::anyhow!(
            "Failed to get your Instagram account information. Please ensure you've granted the necessary permissions and your account is a Business or Creator account."
        ));
    }

    #[derive(Debug, Deserialize)]
    struct InstagramAccount {
        id: String,
        username: Option<String>,
    }

    let account: InstagramAccount = account_response.json().await?;
    info!("Instagram Business Account ID: {} (username: {:?})", account.id, account.username);
    
    Ok(account.id)
}

