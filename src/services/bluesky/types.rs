use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BlueskyError {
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
    #[error("Post too long: {0} graphemes (max 300)")]
    PostTooLong(usize),
}

impl From<reqwest::Response> for BlueskyError {
    fn from(response: reqwest::Response) -> Self {
        match response.status() {
            reqwest::StatusCode::UNAUTHORIZED => BlueskyError::Unauthorized,
            reqwest::StatusCode::FORBIDDEN => BlueskyError::Forbidden,
            reqwest::StatusCode::NOT_FOUND => BlueskyError::NotFound,
            reqwest::StatusCode::BAD_REQUEST => {
                BlueskyError::BadRequest(response.status().to_string())
            }
            reqwest::StatusCode::TOO_MANY_REQUESTS => BlueskyError::RateLimitExceeded,
            _ => BlueskyError::Internal(response.status().to_string()),
        }
    }
}

impl From<reqwest::Error> for BlueskyError {
    fn from(error: reqwest::Error) -> Self {
        BlueskyError::Internal(error.to_string())
    }
}

impl From<serde_json::Error> for BlueskyError {
    fn from(error: serde_json::Error) -> Self {
        BlueskyError::Internal(error.to_string())
    }
}

impl From<anyhow::Error> for BlueskyError {
    fn from(error: anyhow::Error) -> Self {
        BlueskyError::Internal(error.to_string())
    }
}

/// Request to create a Bluesky post (record)
#[derive(Debug, Serialize)]
pub struct CreateRecordRequest {
    /// Repository (DID or handle)
    pub repo: String,
    /// Collection (always "app.bsky.feed.post" for posts)
    pub collection: String,
    /// Record data
    pub record: PostRecord,
}

/// Post record data
#[derive(Debug, Serialize)]
pub struct PostRecord {
    /// Text content of the post
    pub text: String,
    /// Created at timestamp (ISO 8601)
    #[serde(rename = "createdAt")]
    pub created_at: String,
    /// Facets for rich text (mentions, links, hashtags)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facets: Option<Vec<Facet>>,
    /// Embed for images
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embed: Option<PostEmbed>,
}

/// Post embed (for images)
#[derive(Debug, Serialize)]
pub struct PostEmbed {
    #[serde(rename = "$type")]
    pub type_field: String,
    pub images: Vec<EmbedImage>,
}

/// Embed image
#[derive(Debug, Serialize)]
pub struct EmbedImage {
    pub image: BlobRef,
    pub alt: String,
}

/// Blob reference (from uploadBlob response)
#[derive(Debug, Serialize, Deserialize)]
pub struct BlobRef {
    #[serde(rename = "$type")]
    pub type_field: String,
    pub ref_field: BlobRefData,
    pub mime_type: String,
    pub size: usize,
}

/// Blob reference data
#[derive(Debug, Serialize, Deserialize)]
pub struct BlobRefData {
    #[serde(rename = "$link")]
    pub link: String,
}

/// Embed blob reference for images
#[derive(Debug, Serialize)]
pub struct EmbedBlobRef {
    pub image: BlobRef,
    pub alt: String,
}

/// Facet for rich text formatting
#[derive(Debug, Serialize)]
pub struct Facet {
    pub index: ByteSlice,
    pub features: Vec<FacetFeature>,
}

/// Byte slice for facet indexing
#[derive(Debug, Serialize)]
pub struct ByteSlice {
    pub byte_start: usize,
    pub byte_end: usize,
}

/// Facet feature (mention, link, or tag)
#[derive(Debug, Serialize)]
#[serde(tag = "$type")]
pub enum FacetFeature {
    #[serde(rename = "app.bsky.richtext.facet#mention")]
    Mention {
        did: String,
    },
    #[serde(rename = "app.bsky.richtext.facet#link")]
    Link {
        uri: String,
    },
    #[serde(rename = "app.bsky.richtext.facet#tag")]
    Tag {
        tag: String,
    },
}

/// Response from creating a record
#[derive(Debug, Deserialize)]
pub struct CreateRecordResponse {
    pub uri: String,
    pub cid: String,
}

/// Session information
#[derive(Debug, Deserialize)]
pub struct Session {
    pub did: String,
    pub handle: String,
    pub email: Option<String>,
    pub access_jwt: String,
    pub refresh_jwt: String,
}

