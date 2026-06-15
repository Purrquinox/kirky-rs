use serde::{Deserialize, Serialize};

// Shared sub-objects -----------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthorProfile {
    pub username: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub avatar: Option<String>,
    pub verified: bool,
}

/// Abbreviated author attached to every post and comment.
/// `profile` is `None` only when the author's account has been deleted.
#[derive(Debug, Clone, Deserialize)]
pub struct Author {
    pub profile: Option<AuthorProfile>,
}

/// Abbreviated post embedded in quote-posts.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotePost {
    pub id: String,
    pub title: Option<String>,
    pub content: String,
    pub image_url: Option<String>,
    pub published_at: Option<String>,
    pub created_at: String,
    pub author: Author,
}

// Post -------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Post {
    pub id: String,
    pub title: Option<String>,
    pub content: String,
    pub image_url: Option<String>,
    /// Only present on draft-aware endpoints (`POST /posts`, `GET /posts/mine`).
    pub published: Option<bool>,
    pub published_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub author: Author,
    pub quote_of: Option<QuotePost>,
    pub likes_count: u64,
    pub reposts_count: u64,
    pub comments_count: u64,
    pub is_liked: bool,
    pub is_reposted: bool,
    pub is_bookmarked: bool,
    pub hashtags: Vec<String>,
}

// Request types ----------------------------------------------------------------

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePostRequest {
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    /// Set to `false` to save as a draft. Defaults to `true` server-side.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_of_id: Option<String>,
}

/// For nullable patch fields, use `Some(None)` to explicitly clear and `None` to leave unchanged.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePostRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// `Some(None)` clears the title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<Option<String>>,
    /// `Some(None)` removes the image. `Some(Some(url))` sets a new URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<Option<String>>,
    /// Set to `true` to publish a draft.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published: Option<bool>,
}

// Response wrappers ------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct PostResponse {
    pub post: Post,
}

#[derive(Debug, Deserialize)]
pub struct PostsResponse {
    pub posts: Vec<Post>,
    pub total: u64,
}
