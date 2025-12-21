use crate::services::x::types::{
    XError, CreateTweetRequest, CreateTweetResponse,
};

const X_API_V2_URL: &str = "https://api.twitter.com/2";
const X_API_V1_URL: &str = "https://upload.twitter.com/1.1";

pub struct XClient {
    access_token: String,
    client: reqwest::Client,
}

impl XClient {
    pub fn new(access_token: String) -> Self {
        Self {
            access_token,
            client: reqwest::Client::new(),
        }
    }

    /// Upload media to Twitter
    /// Returns media_id_string that can be used in tweet creation
    pub async fn upload_media(
        &self,
        media_data: &[u8],
        media_type: &str,
    ) -> Result<String, XError> {
        let url = format!("{}/media/upload", X_API_V1_URL);
        
        // Twitter media upload uses multipart/form-data
        let form = reqwest::multipart::Form::new()
            .part("media", reqwest::multipart::Part::bytes(media_data.to_vec())
                .file_name("media")
                .mime_str(media_type)
                .map_err(|e| XError::Internal(format!("Invalid media type: {}", e)))?);

        let resp = self
            .client
            .post(&url)
            .bearer_auth(&self.access_token)
            .multipart(form)
            .send()
            .await?
            .error_for_status()?;

        let response: crate::services::x::types::MediaUploadResponse = resp.json().await?;
        Ok(response.media_id_string)
    }

    /// Create a tweet
    pub async fn create_tweet(
        &self,
        req: &CreateTweetRequest,
    ) -> Result<CreateTweetResponse, XError> {
        // Validate character limit
        if req.text.len() > 280 {
            return Err(XError::TweetTooLong(req.text.len()));
        }

        let url = format!("{}/tweets", X_API_V2_URL);
        
        let mut body = serde_json::json!({
            "text": req.text
        });
        
        // Add media if provided
        if let Some(media) = &req.media {
            body["media"] = serde_json::json!({
                "media_ids": media.media_ids
            });
        }
        
        // Add reply_to if provided (for threads)
        if let Some(reply_to_id) = &req.reply_to {
            body["reply"] = serde_json::json!({
                "in_reply_to_tweet_id": reply_to_id
            });
        }

        let resp = self
            .client
            .post(&url)
            .bearer_auth(&self.access_token)
            .json(&body)
            .send()
            .await?
            .error_for_status()?;

        let response: CreateTweetResponse = resp.json().await?;

        Ok(response)
    }
}

