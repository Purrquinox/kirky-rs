use serde::{Deserialize, Serialize};

use super::post::Author;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    pub id: String,
    pub content: String,
    pub image_url: Option<String>,
    pub parent_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub author: Author,
    pub likes_count: u64,
    pub is_liked: bool,
    /// Direct replies; present only on top-level comments from `GET /posts/:id/comments`.
    #[serde(default)]
    pub replies: Vec<CommentReply>,
}

/// Reply shape — same as `Comment` but without a nested `replies` array.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommentReply {
    pub id: String,
    pub content: String,
    pub image_url: Option<String>,
    pub parent_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub author: Author,
    pub likes_count: u64,
    pub is_liked: bool,
}

// Request types ----------------------------------------------------------------

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCommentRequest {
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    /// ID of the top-level comment to reply to. Omit for top-level comments.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct UpdateCommentRequest {
    pub content: String,
}

// Response wrappers ------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct CommentResponse {
    pub comment: Comment,
}

#[derive(Debug, Deserialize)]
pub struct CommentsResponse {
    pub comments: Vec<Comment>,
}
