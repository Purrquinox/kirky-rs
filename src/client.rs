use std::sync::Arc;

use reqwest::RequestBuilder;
use serde::de::DeserializeOwned;
use tokio::sync::RwLock;

use crate::error::{KirkyError, Result};

pub struct TokenStore {
    pub access_token: Option<String>,
    pub refresh_token: Option<String>,
}

/// A file to upload in a multipart request.
pub struct UploadFile {
    pub bytes: Vec<u8>,
    pub filename: String,
    pub content_type: String,
}

#[derive(Clone)]
pub struct KirkyClient {
    pub(crate) http: reqwest::Client,
    pub(crate) base_url: String,
    pub(crate) auth_url: String,
    pub(crate) tokens: Arc<RwLock<TokenStore>>,
}

impl KirkyClient {
    pub fn new() -> Self {
        Self::with_urls("https://api.kirky.app", "https://auth.kirky.app")
    }

    pub fn with_urls(base_url: &str, auth_url: &str) -> Self {
        Self {
            http: reqwest::Client::new(),
            base_url: base_url.trim_end_matches('/').to_string(),
            auth_url: auth_url.trim_end_matches('/').to_string(),
            tokens: Arc::new(RwLock::new(TokenStore {
                access_token: None,
                refresh_token: None,
            })),
        }
    }

    pub async fn set_tokens(
        &self,
        access_token: impl Into<String>,
        refresh_token: impl Into<String>,
    ) {
        let mut t = self.tokens.write().await;
        t.access_token = Some(access_token.into());
        t.refresh_token = Some(refresh_token.into());
    }

    pub async fn clear_tokens(&self) {
        let mut t = self.tokens.write().await;
        t.access_token = None;
        t.refresh_token = None;
    }

    pub(crate) fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    pub(crate) fn auth_url_for(&self, path: &str) -> String {
        format!("{}{}", self.auth_url, path)
    }

    async fn parse_response<T: DeserializeOwned>(&self, resp: reqwest::Response) -> Result<T> {
        let status = resp.status();
        if status.is_success() {
            Ok(resp.json::<T>().await?)
        } else {
            let msg = resp
                .json::<serde_json::Value>()
                .await
                .ok()
                .and_then(|v| v["error"].as_str().map(str::to_string))
                .unwrap_or_else(|| {
                    status
                        .canonical_reason()
                        .unwrap_or("unknown error")
                        .to_string()
                });
            Err(KirkyError::Api {
                status: status.as_u16(),
                message: msg,
            })
        }
    }

    /// Execute an unauthenticated request.
    pub(crate) async fn execute<T: DeserializeOwned>(&self, req: RequestBuilder) -> Result<T> {
        self.parse_response(req.send().await?).await
    }

    /// Execute an authenticated request, automatically refreshing on 401.
    ///
    /// `make_req` is called with the current access token and must return a ready-to-send
    /// `RequestBuilder`. It is called a second time if a token refresh is needed, so it must
    /// be `Fn` (not `FnOnce`).
    pub(crate) async fn execute_authed<T, F>(&self, make_req: F) -> Result<T>
    where
        T: DeserializeOwned,
        F: Fn(String) -> RequestBuilder,
    {
        let token = self
            .tokens
            .read()
            .await
            .access_token
            .clone()
            .ok_or(KirkyError::Unauthenticated)?;

        let resp = make_req(token).send().await?;

        if resp.status() == 401 {
            let new_token = self.do_refresh().await?;
            let resp2 = make_req(new_token).send().await?;
            self.parse_response(resp2).await
        } else {
            self.parse_response(resp).await
        }
    }

    async fn do_refresh(&self) -> Result<String> {
        let refresh_token = self
            .tokens
            .read()
            .await
            .refresh_token
            .clone()
            .ok_or(KirkyError::SessionExpired)?;

        let resp = self
            .http
            .post(self.auth_url_for("/auth/refresh"))
            .json(&serde_json::json!({ "refreshToken": refresh_token }))
            .send()
            .await?;

        if resp.status() == 401 {
            self.clear_tokens().await;
            return Err(KirkyError::SessionExpired);
        }

        let data = self
            .parse_response::<crate::models::auth::RefreshResponse>(resp)
            .await?;

        self.tokens.write().await.access_token = Some(data.access_token.clone());
        Ok(data.access_token)
    }

    // Sub-client accessors -------------------------------------------------------

    pub fn auth(&self) -> crate::auth::AuthClient<'_> {
        crate::auth::AuthClient { client: self }
    }

    pub fn users(&self) -> crate::users::UsersClient<'_> {
        crate::users::UsersClient { client: self }
    }

    pub fn posts(&self) -> crate::posts::PostsClient<'_> {
        crate::posts::PostsClient { client: self }
    }

    pub fn comments(&self) -> crate::comments::CommentsClient<'_> {
        crate::comments::CommentsClient { client: self }
    }

    pub fn feed(&self) -> crate::feed::FeedClient<'_> {
        crate::feed::FeedClient { client: self }
    }

    pub fn notifications(&self) -> crate::notifications::NotificationsClient<'_> {
        crate::notifications::NotificationsClient { client: self }
    }

    pub fn search(&self) -> crate::search::SearchClient<'_> {
        crate::search::SearchClient { client: self }
    }

    pub fn explore(&self) -> crate::explore::ExploreClient<'_> {
        crate::explore::ExploreClient { client: self }
    }

    pub fn images(&self) -> crate::images::ImagesClient<'_> {
        crate::images::ImagesClient { client: self }
    }
}

impl Default for KirkyClient {
    fn default() -> Self {
        Self::new()
    }
}
