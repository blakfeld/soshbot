use crate::services::threads::types::{
    ThreadsError, CreateThreadRequest, CreateThreadResponse,
};

const THREADS_API_URL: &str = "https://graph.threads.net/v1.0";

pub struct ThreadsClient {
    access_token: String,
    threads_user_id: String,
    client: reqwest::Client,
}

impl ThreadsClient {
    pub fn new(access_token: String, threads_user_id: String) -> Self {
        Self {
            access_token,
            threads_user_id,
            client: reqwest::Client::new(),
        }
    }

    /// Create a Threads post
    pub async fn create_thread(
        &self,
        req: &CreateThreadRequest,
    ) -> Result<CreateThreadResponse, ThreadsError> {
        let url = format!("{}/{}/threads", THREADS_API_URL, self.threads_user_id);
        
        let mut params: Vec<(&str, String)> = vec![];
        
        if let Some(text) = &req.text {
            params.push(("text", text.clone()));
        }
        
        if let Some(media_urls) = &req.media_urls {
            // Threads API accepts media_urls as a comma-separated string
            let media_urls_str = media_urls.join(",");
            params.push(("media_urls", media_urls_str));
        }

        let resp = self
            .client
            .post(&url)
            .bearer_auth(&self.access_token)
            .form(&params)
            .send()
            .await?
            .error_for_status()?;

        let resp_json: serde_json::Value = resp.json().await?;
        let response: CreateThreadResponse = serde_json::from_value(resp_json)?;

        Ok(response)
    }
}

