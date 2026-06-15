use crate::client::KirkyClient;
use crate::error::Result;
use crate::models::{FeedResponse, ForYouResponse};

pub struct FeedClient<'a> {
    pub(crate) client: &'a KirkyClient,
}

impl<'a> FeedClient<'a> {
    /// Following feed — chronological posts and reposts from followed accounts plus your own.
    ///
    /// Use `has_more` in the response to implement infinite scroll. Deduplicate items by `id`
    /// on the client since offset-based pagination can produce duplicates when new posts arrive.
    pub async fn following(
        &self,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<FeedResponse> {
        let url = self.client.url("/feed");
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

    /// Algorithmic For You feed — recent posts scored by engagement, recency, and social signals.
    ///
    /// Only original posts are included (no reposts). Posts older than 7 days and posts from
    /// blocked users are excluded.
    pub async fn for_you(
        &self,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<ForYouResponse> {
        let url = self.client.url("/feed/for-you");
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
