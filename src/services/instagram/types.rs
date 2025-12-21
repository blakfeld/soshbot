use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum InstagramError {
    #[error("Internal error: {0}")]
    Internal(String),
    #[error("Unauthorized")]
    Unauthorized,
    #[error("Forbidden")]
    Forbidden,
    #[error("Not Found")]
    NotFound,
    #[error("Method Not Allowed")]
    MethodNotAllowed,
    #[error("Internal Server Error")]
    InternalServerError,
}

impl From<reqwest::Response> for InstagramError {
    fn from(response: reqwest::Response) -> Self {
        match response.status() {
            reqwest::StatusCode::UNAUTHORIZED => InstagramError::Unauthorized,
            reqwest::StatusCode::FORBIDDEN => InstagramError::Forbidden,
            reqwest::StatusCode::NOT_FOUND => InstagramError::NotFound,
            reqwest::StatusCode::METHOD_NOT_ALLOWED => InstagramError::MethodNotAllowed,
            reqwest::StatusCode::INTERNAL_SERVER_ERROR => InstagramError::InternalServerError,
            _ => InstagramError::Internal(response.status().to_string()),
        }
    }
}

impl From<reqwest::Error> for InstagramError {
    fn from(error: reqwest::Error) -> Self {
        InstagramError::Internal(error.to_string())
    }
}

impl From<serde_json::Error> for InstagramError {
    fn from(error: serde_json::Error) -> Self {
        InstagramError::Internal(error.to_string())
    }
}

impl From<anyhow::Error> for InstagramError {
    fn from(error: anyhow::Error) -> Self {
        InstagramError::Internal(error.to_string())
    }
}

#[derive(Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum InstagramStatusCode {
    Expired,
    Error,
    Finished,
    InProgress,
    Published,
}

impl AsRef<str> for InstagramStatusCode {
    fn as_ref(&self) -> &str {
        match self {
            InstagramStatusCode::Expired => "EXPIRED",
            InstagramStatusCode::Error => "ERROR",
            InstagramStatusCode::Finished => "FINISHED",
            InstagramStatusCode::InProgress => "IN_PROGRESS",
            InstagramStatusCode::Published => "PUBLISHED",
        }
    }
}

#[derive(Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum MediaUrl {
    #[serde(rename = "image_url")]
    Image(String),

    #[serde(rename = "video_url")]
    Video(String),
}

impl AsRef<str> for MediaUrl {
    fn as_ref(&self) -> &str {
        match self {
            MediaUrl::Image(url) => url,
            MediaUrl::Video(url) => url,
        }
    }
}

#[derive(Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum MediaType {
    Carousel,
    Reels,
    Stories,
}

impl AsRef<str> for MediaType {
    fn as_ref(&self) -> &str {
        match self {
            MediaType::Carousel => "CAROUSEL",
            MediaType::Reels => "REELS",
            MediaType::Stories => "STORY",
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "media_type")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CreateContainerRequest {
    Carousel {
        #[serde(rename = "children")]
        child_container_ids: Vec<String>,

        #[serde(rename = "alt_text")]
        alt_text: String,

        #[serde(rename = "collaborators")]
        collaborators: Vec<String>,

        #[serde(rename = "cover_url")]
        cover_url: String,

        #[serde(flatten)]
        media_url: MediaUrl,

        #[serde(rename = "resumeable", default)]
        resumeable: bool,
    },
    Reels {
        #[serde(rename = "video_url")]
        media_url: MediaUrl,

        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,

        #[serde(default, skip_serializing_if = "Option::is_none")]
        cover_url: Option<String>,

        #[serde(rename = "share_to_feed", default)]
        share_to_feed: bool,
    },
    Stories {
        #[serde(rename = "video_url")]
        media_url: MediaUrl,

        #[serde(rename = "resumeable", default, skip_serializing_if = "std::ops::Not::not")]
        resumable: bool,
    },
    CarouselImage {
        #[serde(flatten)]
        media_url: MediaUrl,

        #[serde(rename = "alt_text")]
        alt_text: Option<String>,
        
        #[serde(rename = "is_carousel_item", default = "always_false", deserialize_with = "always_false_deserializer")]
        is_carousel_item: bool,
    },
    Image {
        #[serde(rename = "alt_text")]
        alt_text: Option<String>,

        #[serde(rename = "collaborators")]
        collaborators: Vec<String>,

        #[serde(rename = "cover_url")]
        cover_url: Option<String>,

        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,


        #[serde(flatten)]
        media_url: MediaUrl,

        #[serde(rename = "resumeable", default)]
        resumeable: bool,

        #[serde(rename = "is_carousel_item", default)]
        is_carousel_item: bool,
    }
}

#[derive(Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CreateContainerResponse {
    #[serde(rename = "id")]
    pub container_id: String,
}



#[derive(Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PublishRequest {
    #[serde(rename = "creation_id")]
    pub container_id: String,
}

#[derive(Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PublishResponse {
    pub id: String,
}

#[derive(Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GetContainerStatusRequest {
    #[serde(skip_serializing)]
    pub container_id: String,

    #[serde(rename = "fields", default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<String>,
}

#[derive(Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GetContainerStatusResponse {
    #[serde(rename = "id")]
    pub id: String,

    #[serde(rename = "status")]
    pub error_message: String,

    #[serde(rename = "status_code")]
    pub status_code: InstagramStatusCode,

}

fn always_false() -> bool {
    false
}

fn always_false_deserializer<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: serde::Deserializer<'de>,
{
    // The key is to consume the input value without using it, then return false.
    // We can attempt to deserialize it as a bool, but ignore the result.
    let _ = bool::deserialize(deserializer); 
    Ok(false)
}

