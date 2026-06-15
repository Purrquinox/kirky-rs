use serde::Deserialize;

use crate::client::KirkyClient;
use crate::error::Result;

#[derive(Debug, Deserialize)]
pub struct RootResponse {
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct HealthResponse {
    pub status: String,
}

pub struct SystemClient<'a> {
    pub(crate) client: &'a KirkyClient,
}

impl<'a> SystemClient<'a> {
    /// Confirm the API is running (no auth required).
    pub async fn root(&self) -> Result<RootResponse> {
        self.client
            .execute(self.client.http.get(self.client.url("/")))
            .await
    }

    /// Structured health check (no auth required).
    pub async fn health(&self) -> Result<HealthResponse> {
        self.client
            .execute(self.client.http.get(self.client.url("/health")))
            .await
    }
}
