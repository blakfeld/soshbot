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
            .map_err(|_| anyhow::anyhow!("INSTAGRAM_REDIRECT_URI environment variable not set"))?;

        // Validate redirect_uri is not empty
        if redirect_uri.trim().is_empty() {
            return Err(anyhow::anyhow!("INSTAGRAM_REDIRECT_URI is set but empty"));
        }

        // Normalize redirect_uri - prefer https:// for OAuth (required by Instagram)
        let redirect_uri_trimmed = redirect_uri.trim();
        if !redirect_uri_trimmed.starts_with("http://") && !redirect_uri_trimmed.starts_with("https://") {
            // If it's just a hostname:port, prefer https:// (required for Instagram OAuth)
            if redirect_uri_trimmed.contains(':') && !redirect_uri_trimmed.contains('/') {
                redirect_uri = format!("https://{}", redirect_uri_trimmed);
                warn!("Auto-prefixed redirect URI with https:// (required for Instagram OAuth): {}", redirect_uri);
            } else {
                return Err(anyhow::anyhow!(
                    "INSTAGRAM_REDIRECT_URI must be a full URL starting with http:// or https://. \
                    Note: Instagram OAuth requires https://. \
                    Current value: '{}'. \
                    Example: https://localhost/admin/channels/instagram/oauth/callback (for nginx on port 443)",
                    redirect_uri_trimmed
                ));
            }
        } else if redirect_uri_trimmed.starts_with("http://") {
            // Warn if using http:// as Instagram OAuth requires https://
            warn!("Using http:// for redirect URI. Instagram OAuth requires https://. Consider using https:// for production.");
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
        
        // Remove any trailing slashes (Instagram OAuth is strict about this)
        redirect_uri = redirect_uri.trim_end_matches('/').to_string();
        if redirect_uri.ends_with("/admin/channels/instagram/oauth/callback/") {
            redirect_uri = redirect_uri.trim_end_matches('/').to_string();
        }
        
        // Log the final redirect URI for debugging
        info!("Using redirect URI: {}", redirect_uri);
        info!("IMPORTANT: This redirect URI must match EXACTLY in Meta Dashboard:");
        info!("  1. Instagram > API setup with Instagram login > Set up Instagram business login > OAuth redirect URIs");
        info!("  2. Facebook > Settings > Basic > Valid OAuth Redirect URIs (may also be required)");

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
    info!("Full OAuth URL (first 200 chars): {}...", &auth_url.chars().take(200).collect::<String>());
    info!("URL-encoded redirect_uri: {}", urlencoding::encode(&config.redirect_uri));
    
    Ok(auth_url)
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
    token_type: Option<String>,
    expires_in: Option<u64>,
}


#[derive(Debug, Deserialize)]
struct InstagramTokenData {
    access_token: String,
    user_id: String, // Instagram-scoped user ID
    permissions: String,
}

#[derive(Debug, Deserialize)]
struct InstagramTokenResponse {
    data: Vec<InstagramTokenData>,
}

/// Exchange OAuth code for access token using Instagram Business Login
/// See: https://developers.facebook.com/docs/instagram-platform/instagram-api-with-instagram-login/business-login
pub async fn exchange_code_for_token(
    config: &InstagramOAuthConfig,
    code: &str,
) -> Result<String> {
    let client = Client::new();
    
    // Step 1: Exchange code for short-lived access token
    // Instagram Business Login uses POST with form data
    let mut form = HashMap::new();
    form.insert("client_id", config.app_id.as_str());
    form.insert("client_secret", config.app_secret.as_str());
    form.insert("grant_type", "authorization_code");
    form.insert("redirect_uri", config.redirect_uri.as_str());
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
        warn!("Redirect URI used: {}", config.redirect_uri);
        warn!("URL-encoded redirect URI: {}", urlencoding::encode(&config.redirect_uri));
        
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
                        if error_msg.contains("Invalid redirect_uri") || error_msg.contains("redirect_uri") || error_msg.contains("Invalid callback") {
                            return Err(anyhow::anyhow!(
                                "Invalid redirect URI. Please ensure:\n\
                                1. Your INSTAGRAM_REDIRECT_URI exactly matches what's in Meta App Dashboard\n\
                                2. Configure in BOTH places:\n\
                                   a) Instagram > API setup with Instagram login > Set up Instagram business login > OAuth redirect URIs\n\
                                   b) Facebook > Settings > Basic > Valid OAuth Redirect URIs (may also be required)\n\
                                3. Current redirect URI being used: {}\n\
                                4. URL-encoded version: {}\n\
                                5. Common issues:\n\
                                   - Trailing slash mismatch (URI must NOT end with /)\n\
                                   - http:// vs https:// mismatch\n\
                                   - Port number mismatch (localhost:3000 vs localhost)\n\
                                   - www. prefix mismatch\n\
                                   - Case sensitivity (must match exactly)\n\
                                   - Configured in Instagram settings but not Facebook settings (or vice versa)\n\
                                6. Copy the EXACT redirect URI from your logs and paste it into BOTH locations in Meta Dashboard\n\
                                7. Wait 2-5 minutes after saving in Meta Dashboard before retrying",
                                config.redirect_uri,
                                urlencoding::encode(&config.redirect_uri)
                            ));
                        }
                        if error_msg.contains("Insufficient") || error_msg.contains("developer role") || error_msg.contains("role") {
                            return Err(anyhow::anyhow!(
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
                        return Err(anyhow::anyhow!("OAuth error: {}", error_msg));
                    }
                }
            }
        }
        
        return Err(anyhow::anyhow!("Failed to connect your Instagram account. Error: {}", error_text));
    }

    let token_response: InstagramTokenResponse = response.json().await?;
    let token_data = token_response.data.first()
        .ok_or_else(|| anyhow::anyhow!("No token data in response"))?;
    let short_lived_token = token_data.access_token.clone();
    let instagram_user_id = token_data.user_id.clone();
    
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

