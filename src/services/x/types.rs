use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum XError {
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
    #[error("Tweet too long: {0} characters (max 280)")]
    TweetTooLong(usize),
}

impl From<reqwest::Response> for XError {
    fn from(response: reqwest::Response) -> Self {
        match response.status() {
            reqwest::StatusCode::UNAUTHORIZED => XError::Unauthorized,
            reqwest::StatusCode::FORBIDDEN => XError::Forbidden,
            reqwest::StatusCode::NOT_FOUND => XError::NotFound,
            reqwest::StatusCode::BAD_REQUEST => {
                XError::BadRequest(response.status().to_string())
            }
            reqwest::StatusCode::TOO_MANY_REQUESTS => XError::RateLimitExceeded,
            _ => XError::Internal(response.status().to_string()),
        }
    }
}

impl From<reqwest::Error> for XError {
    fn from(error: reqwest::Error) -> Self {
        XError::Internal(error.to_string())
    }
}

impl From<serde_json::Error> for XError {
    fn from(error: serde_json::Error) -> Self {
        XError::Internal(error.to_string())
    }
}

impl From<anyhow::Error> for XError {
    fn from(error: anyhow::Error) -> Self {
        XError::Internal(error.to_string())
    }
}

/// Request to create a tweet
#[derive(Debug, Serialize)]
pub struct CreateTweetRequest {
    /// Text content of the tweet (max 280 characters)
    pub text: String,
    /// Media IDs to attach (up to 4 images or 1 video)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media: Option<CreateTweetMedia>,
    /// ID of tweet to reply to (for threads)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<String>,
}

/// Media attachment for tweet
#[derive(Debug, Serialize)]
pub struct CreateTweetMedia {
    /// Array of media IDs
    #[serde(rename = "media_ids")]
    pub media_ids: Vec<String>,
}

/// Response from creating a tweet
#[derive(Debug, Deserialize)]
pub struct CreateTweetResponse {
    pub data: TweetData,
}

#[derive(Debug, Deserialize)]
pub struct TweetData {
    /// The ID of the created tweet
    pub id: String,
    /// The text of the tweet
    pub text: String,
}

/// Media upload response (for future use)
#[derive(Debug, Deserialize)]
pub struct MediaUploadResponse {
    pub media_id_string: String,
}

