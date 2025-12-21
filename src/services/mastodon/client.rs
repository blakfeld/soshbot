use crate::services::mastodon::types::{
    MastodonError, CreateStatusRequest, CreateStatusResponse, InstanceInfo,
};
use serde::Deserialize;

pub struct MastodonClient {
    instance_url: String,
    access_token: String,
    client: reqwest::Client,
}

impl MastodonClient {
    pub fn new(instance_url: String, access_token: String) -> Self {
        Self {
            instance_url: instance_url.trim_end_matches('/').to_string(),
            access_token,
            client: reqwest::Client::new(),
        }
    }

    /// Upload media to Mastodon
    /// Returns media ID that can be used in status creation
    pub async fn upload_media(
        &self,
        media_data: &[u8],
        mime_type: &str,
        description: Option<&str>,
    ) -> Result<String, MastodonError> {
        let url = format!("{}/api/v2/media", self.instance_url);
        
        // Mastodon API v2 uses multipart/form-data for media upload
        let mut form = reqwest::multipart::Form::new();
        form = form.part("file", reqwest::multipart::Part::bytes(media_data.to_vec())
            .file_name("media")
            .mime_str(mime_type)
            .map_err(|e| MastodonError::Internal(format!("Invalid media type: {}", e)))?);
        
        if let Some(desc) = description {
            form = form.text("description", desc.to_string());
        }

        let resp = self
            .client
            .post(&url)
            .bearer_auth(&self.access_token)
            .multipart(form)
            .send()
            .await?
            .error_for_status()?;

        #[derive(Deserialize)]
        struct MediaUploadResponse {
            id: String,
        }
        
        let response: MediaUploadResponse = resp.json().await?;
        Ok(response.id)
    }

    /// Get instance information (character limits, etc.)
    pub async fn get_instance_info(&self) -> Result<InstanceInfo, MastodonError> {
        let url = format!("{}/api/v1/instance", self.instance_url);
        
        let resp = self
            .client
            .get(&url)
            .send()
            .await?
            .error_for_status()?;

        let info: InstanceInfo = resp.json().await?;
        Ok(info)
    }

    /// Create a Mastodon status (toot)
    pub async fn create_status(
        &self,
        req: &CreateStatusRequest,
    ) -> Result<CreateStatusResponse, MastodonError> {
        let url = format!("{}/api/v1/statuses", self.instance_url);
        
        let mut form_data = std::collections::HashMap::new();
        form_data.insert("status".to_string(), req.status.clone());
        
        if let Some(media_ids) = &req.media_ids {
            // Mastodon API accepts media_ids as array in JSON, but we'll use form for simplicity
            // For multiple media IDs, we need to send them as separate form fields
            for (index, media_id) in media_ids.iter().enumerate() {
                form_data.insert(format!("media_ids[{}]", index), media_id.clone());
            }
        }
        
        if let Some(spoiler_text) = &req.spoiler_text {
            form_data.insert("spoiler_text".to_string(), spoiler_text.clone());
        }
        
        if let Some(visibility) = &req.visibility {
            form_data.insert("visibility".to_string(), visibility.clone());
        }

        let resp = self
            .client
            .post(&url)
            .bearer_auth(&self.access_token)
            .form(&form_data)
            .send()
            .await?
            .error_for_status()?;

        let response: CreateStatusResponse = resp.json().await?;

        Ok(response)
    }
}

