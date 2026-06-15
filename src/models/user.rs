use serde::{Deserialize, Serialize};

use super::post::Post;

/// Minimal profile used in follower/following lists, block lists, and feed repost attribution.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileSummary {
    pub username: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub avatar: Option<String>,
    pub verified: bool,
}

/// Full public-facing profile including social graph context relative to the viewer.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicProfile {
    pub username: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub avatar: Option<String>,
    pub bio: Option<String>,
    pub website: Option<String>,
    pub location: Option<String>,
    pub banner_image: Option<String>,
    pub verified: bool,
    pub email_public: bool,
    /// Only populated when the user has opted in (`emailPublic: true`).
    pub email: Option<String>,
    pub created_at: String,
    pub followers_count: u64,
    pub following_count: u64,
    /// Whether the authenticated viewer follows this profile.
    pub is_following: bool,
    /// Whether the authenticated viewer has blocked this profile.
    pub is_blocked: bool,
    pub pinned_post: Option<Post>,
}

/// Full private profile returned only from `GET /users/me` (nested inside `PrivateUser`).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrivateProfile {
    pub id: String,
    pub user_id: String,
    pub username: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub avatar: Option<String>,
    pub bio: Option<String>,
    pub website: Option<String>,
    pub location: Option<String>,
    pub banner_image: Option<String>,
    pub verified: bool,
    pub email_public: bool,
    pub created_at: String,
    pub updated_at: String,
    pub followers_count: u64,
    pub following_count: u64,
}

/// Full account object returned only from `GET /users/me`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrivateUser {
    pub id: String,
    pub email: Option<String>,
    pub is_active: bool,
    pub email_verified: Option<String>,
    pub last_login_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub profile: Option<PrivateProfile>,
}

// Request types ----------------------------------------------------------------

/// For nullable patch fields, `Some(None)` explicitly clears the value; `None` leaves it unchanged.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProfileRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bio: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub banner_image: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_public: Option<bool>,
    /// `Some(None)` unpins the current post.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pinned_post_id: Option<Option<String>>,
}

// Response wrappers ------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct PrivateUserResponse {
    pub user: PrivateUser,
}

#[derive(Debug, Deserialize)]
pub struct PublicProfileResponse {
    pub profile: PublicProfile,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProfileResponse {
    pub profile: UpdatedProfile,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatedProfile {
    pub username: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub bio: Option<String>,
    pub website: Option<String>,
    pub location: Option<String>,
    pub banner_image: Option<String>,
    pub avatar: Option<String>,
    pub verified: bool,
    pub email_public: bool,
    pub updated_at: String,
    pub followers_count: u64,
    pub following_count: u64,
}

#[derive(Debug, Deserialize)]
pub struct ProfilesResponse {
    pub profiles: Vec<ProfileSummary>,
    pub total: u64,
}
