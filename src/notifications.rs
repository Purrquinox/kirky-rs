use crate::client::KirkyClient;
use crate::error::Result;
use crate::models::auth::MessageResponse;
use crate::models::notification::{
    NotificationsResponse, RegisterPushRequest, UnreadCountResponse, UnregisterPushRequest,
    VapidKeyResponse,
};

pub struct NotificationsClient<'a> {
    pub(crate) client: &'a KirkyClient,
}

impl<'a> NotificationsClient<'a> {
    /// List notifications for the authenticated user, newest first.
    pub async fn list(
        &self,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<NotificationsResponse> {
        let url = self.client.url("/notifications");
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

    /// Get the number of unread notifications. Use this to drive badge counts.
    pub async fn unread_count(&self) -> Result<UnreadCountResponse> {
        let url = self.client.url("/notifications/unread-count");
        self.client
            .execute_authed(|token| self.client.http.get(&url).bearer_auth(token))
            .await
    }

    /// Mark all notifications as read in one operation.
    pub async fn mark_all_read(&self) -> Result<MessageResponse> {
        let url = self.client.url("/notifications/read-all");
        self.client
            .execute_authed(|token| self.client.http.patch(&url).bearer_auth(token))
            .await
    }

    /// Mark a single notification as read.
    pub async fn mark_read(&self, id: &str) -> Result<MessageResponse> {
        let url = self.client.url(&format!("/notifications/{}/read", id));
        self.client
            .execute_authed(|token| self.client.http.patch(&url).bearer_auth(token))
            .await
    }

    /// Get the VAPID public key needed for Web Push subscriptions. No auth required.
    pub async fn vapid_public_key(&self) -> Result<VapidKeyResponse> {
        let url = self.client.url("/notifications/vapid-public-key");
        self.client
            .execute(self.client.http.get(&url))
            .await
    }

    /// Register a push device (Web Push subscription or iOS APNs token).
    /// Safe to call on every app launch — the server upserts the token.
    pub async fn register_push(&self, req: RegisterPushRequest) -> Result<MessageResponse> {
        let url = self.client.url("/notifications/push/register");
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

    /// Unregister a push device. Call on logout or when the user revokes notification permission.
    pub async fn unregister_push(&self, token_str: impl Into<String>) -> Result<MessageResponse> {
        let url = self.client.url("/notifications/push/unregister");
        let body = UnregisterPushRequest { token: token_str.into() };
        self.client
            .execute_authed(|token| {
                self.client
                    .http
                    .delete(&url)
                    .bearer_auth(token)
                    .json(&body)
            })
            .await
    }
}
