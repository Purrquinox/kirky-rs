use serde::{Deserialize, Serialize};

use super::user::ProfileSummary;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NotificationType {
    Follow,
    LikePost,
    LikeComment,
    Comment,
    Repost,
    Quote,
    Mention,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NotificationActor {
    pub profile: Option<ProfileSummary>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NotificationPostSnippet {
    pub id: String,
    pub content: String,
    pub title: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NotificationCommentSnippet {
    pub id: String,
    pub content: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Notification {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: NotificationType,
    pub read: bool,
    pub created_at: String,
    pub actor: NotificationActor,
    pub post: Option<NotificationPostSnippet>,
    pub comment: Option<NotificationCommentSnippet>,
}

/// Compact event pushed over the SSE stream.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamNotification {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: NotificationType,
    pub created_at: String,
    pub actor: String,
}

// Push registration -----------------------------------------------------------

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PushPlatform {
    Web,
    Ios,
}

#[derive(Debug, Serialize)]
pub struct RegisterPushRequest {
    pub platform: PushPlatform,
    pub token: String,
    /// Required for `Web` platform: P-256 DH public key from the push subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p256dh: Option<String>,
    /// Required for `Web` platform: auth secret from the push subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct UnregisterPushRequest {
    pub token: String,
}

// Response wrappers -----------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct NotificationsResponse {
    pub notifications: Vec<Notification>,
    pub total: u64,
}

#[derive(Debug, Deserialize)]
pub struct UnreadCountResponse {
    pub count: u64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VapidKeyResponse {
    pub public_key: String,
}
