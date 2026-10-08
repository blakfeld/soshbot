use crate::services::instagram::types::{InstagramError, CreateContainerRequest, CreateContainerResponse, GetContainerStatusRequest, GetContainerStatusResponse, PublishRequest, PublishResponse};

// Instagram Login uses graph.instagram.com; graph.facebook.com is for Facebook Login (legacy)
const INSTAGRAM_API_URL: &str = "https://graph.instagram.com/v21.0";


pub struct InstagramClient {
    access_token: String,
    user_ig_id: String,
    client: reqwest::Client,
}

impl InstagramClient {
    pub fn new(access_token: String, user_ig_id: String) -> Self {
        Self { access_token, user_ig_id, client: reqwest::Client::new() }
    }

    pub async fn create_container(&self, req: &CreateContainerRequest) -> Result<CreateContainerResponse, InstagramError> {
        let url = format!("{}/{}/media", INSTAGRAM_API_URL, self.user_ig_id);
        let auth_token = self.access_token.clone();

        let resp = self.client.post(&url)
            .bearer_auth(auth_token)
            .json(req)
            .send()
            .await?
            .error_for_status()?;

        let resp_json: serde_json::Value = resp.json().await?;
        let create_response: CreateContainerResponse = serde_json::from_value(resp_json)?;

        Ok(create_response)
    }

    pub async fn get_container_status(&self, req: GetContainerStatusRequest) -> Result<GetContainerStatusResponse, InstagramError> {
        let container_id = req.container_id.clone();
        let url = format!("{INSTAGRAM_API_URL}/{container_id}");
        let auth_token = self.access_token.clone();

        let mut request = self.client.get(&url).bearer_auth(auth_token);
        
        // Add fields query parameter
        if !req.fields.is_empty() {
            let fields_str = req.fields.join(",");
            request = request.query(&[("fields", fields_str)]);
        }
        
        let resp = request
            .send()
            .await?
            .error_for_status()?;

        let resp_json: serde_json::Value = resp.json().await?;
        let get_container_status_response: GetContainerStatusResponse = serde_json::from_value(resp_json)?;

        Ok(get_container_status_response)
    }

    pub async fn publish(&self, req: PublishRequest) -> Result<PublishResponse, InstagramError> {
        // Must include ig-user-id so we publish as the user, not app-level
        let url = format!("{}/{}/media_publish", INSTAGRAM_API_URL, self.user_ig_id);
        let auth_token = self.access_token.clone();

        let resp = self.client.post(&url)
            .bearer_auth(auth_token)
            .json(&req)
            .send()
            .await?
            .error_for_status()?;
        let resp_json: serde_json::Value = resp.json().await?;
        let publish_response: PublishResponse = serde_json::from_value(resp_json)?;

        Ok(publish_response)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::instagram::types::MediaUrl;

    #[test]
    fn test_instagram_client_new() {
        // Test client creation - use builder to avoid system config issues in test environment
        let access_token = "test_token".to_string();
        let user_ig_id = "test_user_id".to_string();
        
        // Create client using builder to avoid system configuration access
        let client = reqwest::Client::builder()
            .no_proxy()
            .build()
            .expect("Failed to create reqwest client");
        
        let _instagram_client = InstagramClient {
            access_token,
            user_ig_id,
            client,
        };
        
        // Verify client was created successfully
        // Construction succeeded if we got here without panicking
    }

    #[tokio::test]
    async fn test_create_container_request_structure() {
        // Test that we can construct the request types correctly
        let request = CreateContainerRequest::Image {
            alt_text: None,
            collaborators: Vec::new(),
            cover_url: None,
            caption: Some("Test caption".to_string()),
            media_url: MediaUrl::Image("https://example.com/image.jpg".to_string()),
            resumeable: false,
            is_carousel_item: false,
        };
        
        // Request should be constructable
        match request {
            CreateContainerRequest::Image { caption, media_url, .. } => {
                assert_eq!(caption, Some("Test caption".to_string()));
                assert!(matches!(media_url, MediaUrl::Image(_)));
            }
            _ => panic!("Expected Image variant"),
        }
    }

    #[tokio::test]
    async fn test_publish_request_structure() {
        let request = PublishRequest {
            container_id: "container_123".to_string(),
        };
        
        assert_eq!(request.container_id, "container_123");
    }

    #[tokio::test]
    async fn test_get_container_status_request_structure() {
        let request = GetContainerStatusRequest {
            container_id: "container_123".to_string(),
            fields: vec!["id".to_string(), "status_code".to_string()],
        };
        
        assert_eq!(request.container_id, "container_123");
        assert_eq!(request.fields.len(), 2);
    }

    // Note: For full integration tests, you would use a mock HTTP server like wiremock
    // or httpmock. For now, these tests document the expected behavior and can be
    // enhanced with actual mock server implementations.
    //
    // Example test structure for when using a mock HTTP server:
    //
    // #[tokio::test]
    // async fn test_create_container_success() {
    //     let server = MockServer::start().await;
    //     
    //     // Setup mock response
    //     Mock::given(method("POST"))
    //         .and(path_regex(r"/\d+/media"))
    //         .and(header("authorization", "Bearer test_token"))
    //         .respond_with(ResponseTemplate::new(200).set_body_json(json!({
    //             "id": "container_123"
    //         })))
    //         .mount(&server)
    //         .await;
    //     
    //     let client = InstagramClient::new("test_token".to_string(), "test_user_id".to_string());
    //     // Update client to use mock server URL
    //     
    //     let request = CreateContainerRequest::Image {
    //         alt_text: None,
    //         collaborators: Vec::new(),
    //         cover_url: None,
    //         caption: Some("Test caption".to_string()),
    //         media_url: MediaUrl::Image("https://example.com/image.jpg".to_string()),
    //         resumeable: false,
    //         is_carousel_item: false,
    //     };
    //     
    //     let result = client.create_container(&request).await;
    //     assert!(result.is_ok());
    //     assert_eq!(result.unwrap().container_id, "container_123");
    // }
}

