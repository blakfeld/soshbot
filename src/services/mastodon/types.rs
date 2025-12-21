use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MastodonError {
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

impl From<reqwest::Response> for MastodonError {
    fn from(response: reqwest::Response) -> Self {
        match response.status() {
            reqwest::StatusCode::UNAUTHORIZED => MastodonError::Unauthorized,
            reqwest::StatusCode::FORBIDDEN => MastodonError::Forbidden,
            reqwest::StatusCode::NOT_FOUND => MastodonError::NotFound,
            reqwest::StatusCode::BAD_REQUEST => {
                MastodonError::BadRequest(response.status().to_string())
            }
            reqwest::StatusCode::TOO_MANY_REQUESTS => MastodonError::RateLimitExceeded,
            _ => MastodonError::Internal(response.status().to_string()),
        }
    }
}

impl From<reqwest::Error> for MastodonError {
    fn from(error: reqwest::Error) -> Self {
        MastodonError::Internal(error.to_string())
    }
}

impl From<serde_json::Error> for MastodonError {
    fn from(error: serde_json::Error) -> Self {
        MastodonError::Internal(error.to_string())
    }
}

impl From<anyhow::Error> for MastodonError {
    fn from(error: anyhow::Error) -> Self {
        MastodonError::Internal(error.to_string())
    }
}

/// Request to create a Mastodon status (toot)
#[derive(Debug, Serialize)]
pub struct CreateStatusRequest {
    /// Text content of the status
    pub status: String,
    /// Media IDs to attach (up to 4)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_ids: Option<Vec<String>>,
    /// Content warning (spoiler text)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spoiler_text: Option<String>,
    /// Visibility: public, unlisted, private, direct
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visibility: Option<String>,
}

/// Response from creating a status
#[derive(Debug, Deserialize)]
pub struct CreateStatusResponse {
    /// The ID of the created status
    pub id: String,
    /// The text content
    pub content: String,
}

/// Mastodon instance information
#[derive(Debug, Deserialize)]
pub struct InstanceInfo {
    /// Maximum character count for statuses
    #[serde(default)]
    pub max_toot_chars: Option<u32>,
    /// Instance URI
    pub uri: Option<String>,
    /// Instance title
    pub title: Option<String>,
}

