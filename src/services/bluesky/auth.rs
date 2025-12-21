use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tracing::info;
use crate::services::bluesky::types::Session;

const BLUESKY_SERVICE_URL: &str = "https://bsky.social";

/// Authenticate with Bluesky using handle and app password
/// Bluesky uses app passwords instead of OAuth for API access
pub async fn authenticate(handle: &str, app_password: &str) -> Result<Session> {
    let client = Client::new();
    
    let url = format!("{}/xrpc/com.atproto.server.createSession", BLUESKY_SERVICE_URL);
    
    #[derive(Serialize)]
    struct AuthRequest {
        identifier: String,
        password: String,
    }
    
    let auth_req = AuthRequest {
        identifier: handle.to_string(),
        password: app_password.to_string(),
    };
    
    let response = client
        .post(&url)
        .json(&auth_req)
        .send()
        .await?;
    
    if !response.status().is_success() {
        let error_text = response.text().await?;
        return Err(anyhow::anyhow!("Failed to authenticate with Bluesky: {}", error_text));
    }
    
    let session: Session = response.json().await?;
    info!("Authenticated Bluesky user: {} (DID: {})", session.handle, session.did);
    
    Ok(session)
}

/// Resolve a handle to a DID (Decentralized Identifier)
pub async fn resolve_handle(handle: &str) -> Result<String> {
    let client = Client::new();
    
    let url = format!("{}/xrpc/com.atproto.identity.resolveHandle", BLUESKY_SERVICE_URL);
    
    let response = client
        .get(&url)
        .query(&[("handle", handle)])
        .send()
        .await?;
    
    if !response.status().is_success() {
        let error_text = response.text().await?;
        return Err(anyhow::anyhow!("Failed to resolve handle: {}", error_text));
    }
    
    #[derive(Deserialize)]
    struct ResolveResponse {
        did: String,
    }
    
    let resolve: ResolveResponse = response.json().await?;
    Ok(resolve.did)
}

