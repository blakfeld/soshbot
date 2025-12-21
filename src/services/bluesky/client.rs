use crate::services::bluesky::types::{
    BlueskyError, CreateRecordRequest, CreateRecordResponse, BlobRef,
};
use unicode_segmentation::UnicodeSegmentation;
use serde::Deserialize;

const BLUESKY_SERVICE_URL: &str = "https://bsky.social";

pub struct BlueskyClient {
    access_jwt: String,
    did: String,
    client: reqwest::Client,
}

impl BlueskyClient {
    pub fn new(access_jwt: String, did: String) -> Self {
        Self {
            access_jwt,
            did,
            client: reqwest::Client::new(),
        }
    }

    /// Count graphemes in text (Bluesky uses grapheme count, not byte count)
    pub fn count_graphemes(text: &str) -> usize {
        text.graphemes(true).count()
    }

    /// Resolve a Bluesky handle to a DID
    /// Uses the com.atproto.identity.resolveHandle endpoint
    pub async fn resolve_handle(&self, handle: &str) -> Result<String, BlueskyError> {
        // Handle format: username.bsky.social or just username
        let full_handle = if handle.contains('.') {
            handle.to_string()
        } else {
            format!("{}.bsky.social", handle)
        };
        
        let url = format!("{}/xrpc/com.atproto.identity.resolveHandle?handle={}", 
                         BLUESKY_SERVICE_URL, 
                         urlencoding::encode(&full_handle));
        
        let resp = self
            .client
            .get(&url)
            .bearer_auth(&self.access_jwt)
            .send()
            .await?;
        
        if !resp.status().is_success() {
            // If resolution fails, return error but don't fail the whole post
            // We'll fall back to placeholder DID
            return Err(BlueskyError::Internal(format!("Failed to resolve handle {}: {}", 
                                                      handle, resp.status())));
        }
        
        #[derive(Deserialize)]
        struct ResolveHandleResponse {
            did: String,
        }
        
        let response: ResolveHandleResponse = resp.json().await?;
        Ok(response.did)
    }

    /// Upload a blob (image) to Bluesky
    /// Returns blob reference that can be used in post embeds
    pub async fn upload_blob(
        &self,
        blob_data: &[u8],
        mime_type: &str,
    ) -> Result<BlobRef, BlueskyError> {
        let url = format!("{}/xrpc/com.atproto.repo.uploadBlob", BLUESKY_SERVICE_URL);
        
        let resp = self
            .client
            .post(&url)
            .bearer_auth(&self.access_jwt)
            .header("Content-Type", mime_type)
            .body(blob_data.to_vec())
            .send()
            .await?
            .error_for_status()?;

        #[derive(Deserialize)]
        struct UploadBlobResponse {
            blob: BlobRef,
        }
        
        let response: UploadBlobResponse = resp.json().await?;
        Ok(response.blob)
    }

    /// Create a Bluesky post
    pub async fn create_post(
        &self,
        text: &str,
        embed: Option<crate::services::bluesky::types::PostEmbed>,
    ) -> Result<CreateRecordResponse, BlueskyError> {
        // Validate grapheme limit (300 graphemes)
        let grapheme_count = Self::count_graphemes(text);
        if grapheme_count > 300 {
            return Err(BlueskyError::PostTooLong(grapheme_count));
        }

        let url = format!("{}/xrpc/com.atproto.repo.createRecord", BLUESKY_SERVICE_URL);
        
        // Get current timestamp in ISO 8601 format
        let created_at = chrono::Utc::now().to_rfc3339();
        
        // Parse facets from text (with DID resolution)
        let facets = crate::services::bluesky::facets::parse_facets(text, Some(self)).await;
        let facets_option = if facets.is_empty() { None } else { Some(facets) };
        
        let record = crate::services::bluesky::types::PostRecord {
            text: text.to_string(),
            created_at,
            facets: facets_option,
            embed,
        };
        
        let req = CreateRecordRequest {
            repo: self.did.clone(),
            collection: "app.bsky.feed.post".to_string(),
            record,
        };

        let resp = self
            .client
            .post(&url)
            .bearer_auth(&self.access_jwt)
            .json(&req)
            .send()
            .await?
            .error_for_status()?;

        let response: CreateRecordResponse = resp.json().await?;

        Ok(response)
    }
}

