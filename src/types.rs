use serde::{Deserialize, Serialize};
use std::fmt;

/// Type-safe wrapper for Post IDs
/// 
/// Prevents accidentally mixing up different ID types (e.g., passing a ChannelId where a PostId is expected)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PostId(pub String);

impl PostId {
    pub fn new(id: impl Into<String>) -> Self {
        PostId(id.into())
    }
    
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<String> for PostId {
    fn from(id: String) -> Self {
        PostId(id)
    }
}

impl From<&str> for PostId {
    fn from(id: &str) -> Self {
        PostId(id.to_string())
    }
}

impl From<PostId> for String {
    fn from(id: PostId) -> Self {
        id.0
    }
}

impl fmt::Display for PostId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Type-safe wrapper for Channel IDs
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ChannelId(pub String);

impl ChannelId {
    pub fn new(id: impl Into<String>) -> Self {
        ChannelId(id.into())
    }
    
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<String> for ChannelId {
    fn from(id: String) -> Self {
        ChannelId(id)
    }
}

impl From<&str> for ChannelId {
    fn from(id: &str) -> Self {
        ChannelId(id.to_string())
    }
}

impl From<ChannelId> for String {
    fn from(id: ChannelId) -> Self {
        id.0
    }
}

impl fmt::Display for ChannelId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Type-safe wrapper for User IDs
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct UserId(pub String);

impl UserId {
    pub fn new(id: impl Into<String>) -> Self {
        UserId(id.into())
    }
    
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<String> for UserId {
    fn from(id: String) -> Self {
        UserId(id)
    }
}

impl From<&str> for UserId {
    fn from(id: &str) -> Self {
        UserId(id.to_string())
    }
}

impl From<UserId> for String {
    fn from(id: UserId) -> Self {
        id.0
    }
}

impl fmt::Display for UserId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Type-safe wrapper for Media Asset IDs
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MediaAssetId(pub String);

impl MediaAssetId {
    pub fn new(id: impl Into<String>) -> Self {
        MediaAssetId(id.into())
    }
    
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<String> for MediaAssetId {
    fn from(id: String) -> Self {
        MediaAssetId(id)
    }
}

impl From<&str> for MediaAssetId {
    fn from(id: &str) -> Self {
        MediaAssetId(id.to_string())
    }
}

impl From<MediaAssetId> for String {
    fn from(id: MediaAssetId) -> Self {
        id.0
    }
}

impl fmt::Display for MediaAssetId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub name: String,
    pub email: String,
    pub password: String,
    pub created_at: u64,
    pub updated_at: u64,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum PostStatus {
    Draft,
    Scheduled,
    Published,
}

impl PostStatus {
    pub fn as_str(&self) -> &str {
        match self {
            PostStatus::Draft => "draft",
            PostStatus::Scheduled => "scheduled",
            PostStatus::Published => "published",
        }
    }
    
    pub fn parse(s: &str) -> Self {
        match s {
            "scheduled" => PostStatus::Scheduled,
            "published" => PostStatus::Published,
            _ => PostStatus::Draft,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, sqlx::FromRow)]
pub struct Post {
    pub id: String,
    pub user_id: String,
    pub media_url: Option<String>,
    pub caption: String,
    pub tags: Vec<String>,
    pub location: Option<String>,
    pub media_type: String,
    pub status: PostStatus,
    pub created_at: u64,
    pub updated_at: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ScheduledPost {
    pub id: String,
    pub post_id: String,
    pub schedule_time: u64,
    pub created_at: u64,
    pub updated_at: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PostChannel {
    pub post_id: String,
    pub channel_id: String,
    pub channel_specific_data: Option<serde_json::Value>, // For channel-specific tags, hashtags, etc.
}

#[derive(Debug, Serialize, Deserialize, Clone, sqlx::FromRow)]
pub struct Channel {
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub channel_type: ChannelType,
    pub created_at: u64,
    pub updated_at: u64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum ChannelType {
    Instagram,
    // Twitter,
    // Facebook,
    // TikTok,
    // YouTube,
    // LinkedIn,
    // Pinterest,
    // Reddit,
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy)]
pub enum ScheduleType {
    SpecificTime,
    Queue,
    Custom,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ScheduledItem {
    pub id: String,
    pub channel: Channel,
    pub schedule_time: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum WeeklySchedule {
    Monday(Option<u64>),
    Tuesday(Option<u64>),
    Wednesday(Option<u64>),
    Thursday(Option<u64>),
    Friday(Option<u64>),
    Saturday(Option<u64>),
}

// UI-specific types for rendering
#[derive(Debug, Serialize, Deserialize)]
pub struct PostWithChannels {
    pub post: Post,
    pub channels: Vec<Channel>,
    pub scheduled_time: Option<u64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ChannelConfig {
    pub channel_id: String,
    pub access_token: String,
    pub user_id: String,
    pub created_at: u64,
    pub updated_at: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ScheduleConfig {
    pub channel_id: String,
    pub schedule_type: ScheduleType,
    pub schedule_time: u64,
    pub created_at: u64,
    pub updated_at: u64,
}

#[derive(Debug, Serialize, Deserialize, Clone, sqlx::FromRow)]
pub struct MediaAsset {
    pub id: String,
    pub user_id: String,
    pub filename: String,
    pub stored_filename: String,
    pub file_path: String,
    pub file_size: u64,
    pub mime_type: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub duration: Option<u32>, // For videos, in seconds
    pub thumbnail_path: Option<String>,
    pub file_hash: Option<String>, // SHA256 hash for duplicate detection
    pub tags: Vec<String>,
    pub created_at: u64,
    pub updated_at: u64,
    pub deleted_at: Option<u64>,
}

#[derive(Debug, Serialize, Deserialize, Clone, sqlx::FromRow)]
pub struct PostTemplate {
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub description: Option<String>,
    pub caption: String, // Template with placeholders like {{date}}, {{location}}
    pub tags: Vec<String>, // Default tags
    pub location: Option<String>, // Default location
    pub default_channels: Vec<String>, // Default channel IDs
    pub created_at: u64,
    pub updated_at: u64,
}

/// Template variable context for placeholder substitution
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct TemplateVariables {
    pub date: Option<String>, // Formatted date (e.g., "2024-12-20")
    pub time: Option<String>, // Formatted time (e.g., "14:30")
    pub datetime: Option<String>, // Combined date and time (e.g., "2024-12-20 14:30")
    pub location: Option<String>, // Override location
    pub custom: std::collections::HashMap<String, String>, // Custom variables
}