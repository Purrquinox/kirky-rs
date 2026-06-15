pub mod auth;
pub mod comment;
pub mod explore;
pub mod notification;
pub mod post;
pub mod user;

// Feed -------------------------------------------------------------------------

use serde::Deserialize;
use user::ProfileSummary;
use post::Post;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum FeedItemType {
    Post,
    Repost,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedItem {
    #[serde(flatten)]
    pub post: Post,
    #[serde(rename = "type")]
    pub item_type: FeedItemType,
    pub reposted_by: Option<ProfileSummary>,
    pub reposted_at: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedResponse {
    pub items: Vec<FeedItem>,
    pub has_more: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ForYouResponse {
    pub items: Vec<Post>,
    pub has_more: bool,
}

// Search -----------------------------------------------------------------------

use explore::Hashtag;
use user::PublicProfile;

#[derive(Debug, Deserialize)]
pub struct SearchAllResponse {
    pub query: String,
    pub users: Vec<PublicProfile>,
    pub posts: Vec<Post>,
    pub hashtags: Vec<Hashtag>,
}

#[derive(Debug, Deserialize)]
pub struct SearchUsersResponse {
    pub profiles: Vec<PublicProfile>,
    pub total: u64,
}

#[derive(Debug, Deserialize)]
pub struct SearchPostsResponse {
    pub posts: Vec<Post>,
    pub total: u64,
}

#[derive(Debug, Deserialize)]
pub struct SearchHashtagsResponse {
    pub hashtags: Vec<Hashtag>,
    pub total: u64,
}

// Images -----------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct UploadResponse {
    pub url: String,
}
