use crate::client::KirkyClient;
use crate::error::Result;
use crate::models::explore::{
    CreateEventRequest, Event, EventsResponse, ExploreOverview, FeatureEventRequest,
    GetEventsParams, HashtagsResponse, TrendingPostsResponse, TrendingWindow,
};

pub struct ExploreClient<'a> {
    pub(crate) client: &'a KirkyClient,
}

impl<'a> ExploreClient<'a> {
    /// Explore overview — top 5 trending hashtags, up to 10 events, up to 10 trending posts.
    pub async fn overview(&self, window: TrendingWindow) -> Result<ExploreOverview> {
        let url = self.client.url("/explore");
        let w = window.as_str();
        self.client
            .execute_authed(|token| {
                self.client
                    .http
                    .get(&url)
                    .bearer_auth(token)
                    .query(&[("window", w)])
            })
            .await
    }

    /// Paginated trending hashtags ranked by recent post activity.
    pub async fn trending_hashtags(
        &self,
        window: TrendingWindow,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<HashtagsResponse> {
        let url = self.client.url("/explore/trending-hashtags");
        let w = window.as_str();
        self.client
            .execute_authed(|token| {
                self.client
                    .http
                    .get(&url)
                    .bearer_auth(token)
                    .query(&[
                        ("window", w),
                        ("limit", &limit.unwrap_or(20).to_string()),
                        ("offset", &offset.unwrap_or(0).to_string()),
                    ])
            })
            .await
    }

    /// Top N trending posts ranked by total engagement within the time window.
    pub async fn trending_posts(
        &self,
        window: TrendingWindow,
        limit: Option<u32>,
    ) -> Result<TrendingPostsResponse> {
        let url = self.client.url("/explore/trending-posts");
        let w = window.as_str();
        self.client
            .execute_authed(|token| {
                self.client
                    .http
                    .get(&url)
                    .bearer_auth(token)
                    .query(&[
                        ("window", w),
                        ("limit", &limit.unwrap_or(20).to_string()),
                    ])
            })
            .await
    }

    /// List active and upcoming events.
    pub async fn list_events(&self, params: GetEventsParams) -> Result<EventsResponse> {
        let url = self.client.url("/explore/events");
        let mut query: Vec<(String, String)> = vec![
            ("limit".to_string(), params.limit.unwrap_or(20).to_string()),
            ("offset".to_string(), params.offset.unwrap_or(0).to_string()),
        ];
        if let Some(f) = params.featured {
            query.push(("featured".to_string(), f.to_string()));
        }
        if let Some(u) = params.upcoming {
            query.push(("upcoming".to_string(), u.to_string()));
        }
        self.client
            .execute_authed(|token| {
                self.client
                    .http
                    .get(&url)
                    .bearer_auth(token)
                    .query(&query)
            })
            .await
    }

    /// Create a new event.
    pub async fn create_event(&self, req: CreateEventRequest) -> Result<Event> {
        let url = self.client.url("/explore/events");
        let body = serde_json::to_value(&req).unwrap();
        self.client
            .execute_authed(|token| {
                self.client
                    .http
                    .post(&url)
                    .bearer_auth(token)
                    .json(&body)
            })
            .await
    }

    /// Set or clear the featured flag on an event.
    pub async fn feature_event(&self, id: &str, featured: bool) -> Result<Event> {
        let url = self.client.url(&format!("/explore/events/{}/featured", id));
        let body = FeatureEventRequest { featured };
        self.client
            .execute_authed(|token| {
                self.client
                    .http
                    .patch(&url)
                    .bearer_auth(token)
                    .json(&body)
            })
            .await
    }
}
