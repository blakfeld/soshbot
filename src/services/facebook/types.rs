use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FacebookError {
    #[error("Internal error: {0}")]
    Internal(String),
    #[error("Unauthorized")]
    Unauthorized,
    #[error("Forbidden")]
    Forbidden,
    #[error("Not Found")]
    NotFound,
    #[error("Bad Request: {0}")]
    BadRequest(String),
    #[error("Rate Limit Exceeded")]
    RateLimitExceeded,
}

impl From<reqwest::Response> for FacebookError {
    fn from(response: reqwest::Response) -> Self {
        match response.status() {
            reqwest::StatusCode::UNAUTHORIZED => FacebookError::Unauthorized,
            reqwest::StatusCode::FORBIDDEN => FacebookError::Forbidden,
            reqwest::StatusCode::NOT_FOUND => FacebookError::NotFound,
            reqwest::StatusCode::BAD_REQUEST => {
                FacebookError::BadRequest(response.status().to_string())
            }
            reqwest::StatusCode::TOO_MANY_REQUESTS => FacebookError::RateLimitExceeded,
            _ => FacebookError::Internal(response.status().to_string()),
        }
    }
}

impl From<reqwest::Error> for FacebookError {
    fn from(error: reqwest::Error) -> Self {
        FacebookError::Internal(error.to_string())
    }
}

impl From<serde_json::Error> for FacebookError {
    fn from(error: serde_json::Error) -> Self {
        FacebookError::Internal(error.to_string())
    }
}

impl From<anyhow::Error> for FacebookError {
    fn from(error: anyhow::Error) -> Self {
        FacebookError::Internal(error.to_string())
    }
}

/// Request to create a photo post on a Facebook Page
#[derive(Debug, Serialize)]
pub struct CreatePhotoPostRequest {
    /// URL of the photo to post
    pub url: String,
    /// Caption/text for the post
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Whether the post is published (default: true)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published: Option<bool>,
}

/// Response from creating a photo post
#[derive(Debug, Deserialize)]
pub struct CreatePhotoPostResponse {
    /// The ID of the created post
    pub id: String,
}

/// Request to create a text-only post on a Facebook Page
#[derive(Debug, Serialize)]
pub struct CreateFeedPostRequest {
    /// Message/text content of the post
    pub message: String,
    /// Whether the post is published (default: true)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published: Option<bool>,
}

/// Response from creating a feed post
#[derive(Debug, Deserialize)]
pub struct CreateFeedPostResponse {
    /// The ID of the created post
    pub id: String,
}

/// Facebook Page information
#[derive(Debug, Serialize, Deserialize)]
pub struct FacebookPage {
    /// Page ID
    pub id: String,
    /// Page name
    pub name: String,
    /// Page access token (for posting)
    pub access_token: String,
}

/// Response from getting user's pages
#[derive(Debug, Deserialize)]
pub struct PagesResponse {
    pub data: Vec<FacebookPage>,
    #[serde(default)]
    pub paging: Option<serde_json::Value>,
}

