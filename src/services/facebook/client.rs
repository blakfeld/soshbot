use crate::services::facebook::types::{
    FacebookError, CreatePhotoPostRequest, CreatePhotoPostResponse,
    CreateFeedPostRequest, CreateFeedPostResponse,
};

const FACEBOOK_GRAPH_API_URL: &str = "https://graph.facebook.com/v18.0";

pub struct FacebookClient {
    page_access_token: String,
    page_id: String,
    client: reqwest::Client,
}

impl FacebookClient {
    pub fn new(page_access_token: String, page_id: String) -> Self {
        Self {
            page_access_token,
            page_id,
            client: reqwest::Client::new(),
        }
    }

    /// Create a photo post on the Facebook Page
    pub async fn create_photo_post(
        &self,
        req: &CreatePhotoPostRequest,
    ) -> Result<CreatePhotoPostResponse, FacebookError> {
        let url = format!("{}/{}/photos", FACEBOOK_GRAPH_API_URL, self.page_id);
        
        let mut params: Vec<(&str, String)> = vec![
            ("url", req.url.clone()),
            ("published", "true".to_string()),
        ];
        
        if let Some(caption) = &req.caption {
            params.push(("caption", caption.clone()));
        }

        let resp = self
            .client
            .post(&url)
            .bearer_auth(&self.page_access_token)
            .form(&params)
            .send()
            .await?
            .error_for_status()?;

        let resp_json: serde_json::Value = resp.json().await?;
        let response: CreatePhotoPostResponse = serde_json::from_value(resp_json)?;

        Ok(response)
    }

    /// Create a text-only post on the Facebook Page
    pub async fn create_feed_post(
        &self,
        req: &CreateFeedPostRequest,
    ) -> Result<CreateFeedPostResponse, FacebookError> {
        let url = format!("{}/{}/feed", FACEBOOK_GRAPH_API_URL, self.page_id);
        
        let params = vec![
            ("message", req.message.clone()),
            ("published", "true".to_string()),
        ];

        let resp = self
            .client
            .post(&url)
            .bearer_auth(&self.page_access_token)
            .form(&params)
            .send()
            .await?
            .error_for_status()?;

        let resp_json: serde_json::Value = resp.json().await?;
        let response: CreateFeedPostResponse = serde_json::from_value(resp_json)?;

        Ok(response)
    }
}

