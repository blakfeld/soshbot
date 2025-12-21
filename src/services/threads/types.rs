use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ThreadsError {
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

impl From<reqwest::Response> for ThreadsError {
    fn from(response: reqwest::Response) -> Self {
        match response.status() {
            reqwest::StatusCode::UNAUTHORIZED => ThreadsError::Unauthorized,
            reqwest::StatusCode::FORBIDDEN => ThreadsError::Forbidden,
            reqwest::StatusCode::NOT_FOUND => ThreadsError::NotFound,
            reqwest::StatusCode::BAD_REQUEST => {
                ThreadsError::BadRequest(response.status().to_string())
            }
            reqwest::StatusCode::TOO_MANY_REQUESTS => ThreadsError::RateLimitExceeded,
            _ => ThreadsError::Internal(response.status().to_string()),
        }
    }
}

impl From<reqwest::Error> for ThreadsError {
    fn from(error: reqwest::Error) -> Self {
        ThreadsError::Internal(error.to_string())
    }
}

impl From<serde_json::Error> for ThreadsError {
    fn from(error: serde_json::Error) -> Self {
        ThreadsError::Internal(error.to_string())
    }
}

impl From<anyhow::Error> for ThreadsError {
    fn from(error: anyhow::Error) -> Self {
        ThreadsError::Internal(error.to_string())
    }
}

/// Request to create a Threads post
#[derive(Debug, Serialize)]
pub struct CreateThreadRequest {
    /// Media URLs (up to 10 images or 1 video)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_urls: Option<Vec<String>>,
    /// Text content of the post (max 500 characters)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// Response from creating a Threads post
#[derive(Debug, Deserialize)]
pub struct CreateThreadResponse {
    /// The ID of the created thread
    pub id: String,
}

