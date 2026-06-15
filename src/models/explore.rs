use serde::{Deserialize, Serialize};

use super::post::Post;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Hashtag {
    pub tag: String,
    pub posts_count: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EventHashtag {
    pub tag: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub image_url: Option<String>,
    pub featured: bool,
    pub hashtag: Option<EventHashtag>,
    pub starts_at: String,
    pub ends_at: Option<String>,
    pub created_at: String,
}

// Time window -----------------------------------------------------------------

#[derive(Debug, Clone, Copy, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TrendingWindow {
    #[default]
    #[serde(rename = "24h")]
    H24,
    #[serde(rename = "7d")]
    D7,
    #[serde(rename = "30d")]
    D30,
}

impl TrendingWindow {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::H24 => "24h",
            Self::D7 => "7d",
            Self::D30 => "30d",
        }
    }
}

// Request types ---------------------------------------------------------------

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateEventRequest {
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub featured: Option<bool>,
    /// Hashtag without the `#` prefix. Created if it does not exist.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hashtag: Option<String>,
    pub starts_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct FeatureEventRequest {
    pub featured: bool,
}

#[derive(Debug, Default)]
pub struct GetEventsParams {
    pub featured: Option<bool>,
    pub upcoming: Option<bool>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

// Response wrappers -----------------------------------------------------------

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExploreOverview {
    pub trending_hashtags: Vec<Hashtag>,
    pub events: Vec<Event>,
    pub trending_posts: Vec<Post>,
}

#[derive(Debug, Deserialize)]
pub struct HashtagsResponse {
    pub hashtags: Vec<Hashtag>,
    pub total: u64,
}

#[derive(Debug, Deserialize)]
pub struct TrendingPostsResponse {
    pub posts: Vec<Post>,
}

#[derive(Debug, Deserialize)]
pub struct EventResponse {
    // The API docs say "Returns the created/updated Event object" without a wrapper key.
    // Flatten to handle both `{ "id": ... }` and `{ "event": { "id": ... } }` shapes.
    #[serde(flatten)]
    pub inner: EventResponseInner,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum EventResponseInner {
    Wrapped { event: Event },
    Direct(Event),
}

impl EventResponseInner {
    pub fn into_event(self) -> Event {
        match self {
            Self::Wrapped { event } => event,
            Self::Direct(e) => e,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct EventsResponse {
    pub events: Vec<Event>,
    pub total: u64,
}
