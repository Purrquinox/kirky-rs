use crate::client::KirkyClient;
use crate::error::Result;
use crate::models::{
    SearchAllResponse, SearchHashtagsResponse, SearchPostsResponse, SearchUsersResponse,
};
use crate::models::post::PostsResponse;

pub struct SearchClient<'a> {
    pub(crate) client: &'a KirkyClient,
}

impl<'a> SearchClient<'a> {
    /// Unified search across users, posts, and hashtags in one request.
    ///
    /// Prefix `q` with `#` to search only hashtags, or `@` to search only users.
    /// `types` is a comma-separated list: `"users,posts,hashtags"`.
    pub async fn all(
        &self,
        q: &str,
        types: Option<&str>,
        limit: Option<u32>,
    ) -> Result<SearchAllResponse> {
        let url = self.client.url("/search/all");
        let mut params = vec![
            ("q".to_string(), q.to_string()),
            ("limit".to_string(), limit.unwrap_or(5).to_string()),
        ];
        if let Some(t) = types {
            params.push(("types".to_string(), t.to_string()));
        }
        self.client
            .execute_authed(|token| {
                self.client
                    .http
                    .get(&url)
                    .bearer_auth(token)
                    .query(&params)
            })
            .await
    }

    /// Search users by username or name (substring match, case-insensitive).
    pub async fn users(
        &self,
        q: &str,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<SearchUsersResponse> {
        let url = self.client.url("/search/users");
        self.client
            .execute_authed(|token| {
                self.client
                    .http
                    .get(&url)
                    .bearer_auth(token)
                    .query(&[
                        ("q", q),
                        ("limit", &limit.unwrap_or(20).to_string()),
                        ("offset", &offset.unwrap_or(0).to_string()),
                    ])
            })
            .await
    }

    /// Search published posts by content or title (substring match, case-insensitive).
    pub async fn posts(
        &self,
        q: &str,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<SearchPostsResponse> {
        let url = self.client.url("/search/posts");
        self.client
            .execute_authed(|token| {
                self.client
                    .http
                    .get(&url)
                    .bearer_auth(token)
                    .query(&[
                        ("q", q),
                        ("limit", &limit.unwrap_or(20).to_string()),
                        ("offset", &offset.unwrap_or(0).to_string()),
                    ])
            })
            .await
    }

    /// Search hashtags by prefix. Results sorted by post count descending.
    /// The leading `#` is stripped automatically if present.
    pub async fn hashtags(
        &self,
        q: &str,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<SearchHashtagsResponse> {
        let url = self.client.url("/search/hashtags");
        self.client
            .execute_authed(|token| {
                self.client
                    .http
                    .get(&url)
                    .bearer_auth(token)
                    .query(&[
                        ("q", q),
                        ("limit", &limit.unwrap_or(20).to_string()),
                        ("offset", &offset.unwrap_or(0).to_string()),
                    ])
            })
            .await
    }

    /// Get published posts tagged with a specific hashtag. Provide the tag without `#`.
    /// Returns an empty result (not 404) if the tag has never been used.
    pub async fn posts_by_hashtag(
        &self,
        tag: &str,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<PostsResponse> {
        let url = self.client.url(&format!("/search/hashtags/{}/posts", tag));
        self.client
            .execute_authed(|token| {
                self.client
                    .http
                    .get(&url)
                    .bearer_auth(token)
                    .query(&[
                        ("limit", limit.unwrap_or(20).to_string()),
                        ("offset", offset.unwrap_or(0).to_string()),
                    ])
            })
            .await
    }
}
