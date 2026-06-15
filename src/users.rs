use crate::client::{KirkyClient, UploadFile};
use crate::error::Result;
use crate::models::auth::MessageResponse;
use crate::models::post::PostsResponse;
use crate::models::user::{
    PrivateUserResponse, ProfilesResponse, PublicProfileResponse, UpdateProfileRequest,
    UpdateProfileResponse,
};

pub struct UsersClient<'a> {
    pub(crate) client: &'a KirkyClient,
}

impl<'a> UsersClient<'a> {
    /// Get the full private account record for the authenticated user.
    pub async fn get_me(&self) -> Result<PrivateUserResponse> {
        let url = self.client.url("/users/me");
        self.client
            .execute_authed(|token| {
                self.client
                    .http
                    .get(&url)
                    .bearer_auth(token)
            })
            .await
    }

    /// Update the authenticated user's profile (JSON fields only).
    pub async fn update_me(&self, req: UpdateProfileRequest) -> Result<UpdateProfileResponse> {
        let url = self.client.url("/users/me");
        let body = serde_json::to_value(&req).unwrap();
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

    /// Update the authenticated user's profile, uploading an avatar and/or banner image.
    ///
    /// Any text fields in `req` are sent as multipart form fields alongside the file(s).
    pub async fn update_me_with_files(
        &self,
        req: UpdateProfileRequest,
        avatar: Option<UploadFile>,
        banner: Option<UploadFile>,
    ) -> Result<UpdateProfileResponse> {
        let url = self.client.url("/users/me");
        let req_json = serde_json::to_value(&req).unwrap();

        self.client
            .execute_authed(|token| {
                let mut form = reqwest::multipart::Form::new();

                if let Some(obj) = req_json.as_object() {
                    for (k, v) in obj {
                        if !v.is_null() {
                            form = form.text(k.clone(), v.to_string().trim_matches('"').to_string());
                        }
                    }
                }

                if let Some(f) = &avatar {
                    let part = reqwest::multipart::Part::bytes(f.bytes.clone())
                        .file_name(f.filename.clone())
                        .mime_str(&f.content_type)
                        .unwrap();
                    form = form.part("avatarFile", part);
                }

                if let Some(f) = &banner {
                    let part = reqwest::multipart::Part::bytes(f.bytes.clone())
                        .file_name(f.filename.clone())
                        .mime_str(&f.content_type)
                        .unwrap();
                    form = form.part("bannerImageFile", part);
                }

                self.client
                    .http
                    .patch(&url)
                    .bearer_auth(token)
                    .multipart(form)
            })
            .await
    }

    /// Get a public profile by username.
    pub async fn get_profile(&self, username: &str) -> Result<PublicProfileResponse> {
        let url = self.client.url(&format!("/users/{}", username));
        self.client
            .execute_authed(|token| self.client.http.get(&url).bearer_auth(token))
            .await
    }

    /// Follow a user. Sends them a `FOLLOW` notification.
    pub async fn follow(&self, username: &str) -> Result<MessageResponse> {
        let url = self.client.url(&format!("/users/{}/follow", username));
        self.client
            .execute_authed(|token| self.client.http.post(&url).bearer_auth(token))
            .await
    }

    /// Unfollow a user.
    pub async fn unfollow(&self, username: &str) -> Result<MessageResponse> {
        let url = self.client.url(&format!("/users/{}/follow", username));
        self.client
            .execute_authed(|token| self.client.http.delete(&url).bearer_auth(token))
            .await
    }

    /// Block a user. Removes all follow relationships in both directions.
    pub async fn block(&self, username: &str) -> Result<MessageResponse> {
        let url = self.client.url(&format!("/users/{}/block", username));
        self.client
            .execute_authed(|token| self.client.http.post(&url).bearer_auth(token))
            .await
    }

    /// Unblock a user.
    pub async fn unblock(&self, username: &str) -> Result<MessageResponse> {
        let url = self.client.url(&format!("/users/{}/block", username));
        self.client
            .execute_authed(|token| self.client.http.delete(&url).bearer_auth(token))
            .await
    }

    /// List users blocked by the authenticated user.
    pub async fn list_blocks(
        &self,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<ProfilesResponse> {
        let url = self.client.url("/users/blocks");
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

    /// List followers of a user.
    pub async fn list_followers(
        &self,
        username: &str,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<ProfilesResponse> {
        let url = self.client.url(&format!("/users/{}/followers", username));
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

    /// List accounts that a user follows.
    pub async fn list_following(
        &self,
        username: &str,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<ProfilesResponse> {
        let url = self.client.url(&format!("/users/{}/following", username));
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

    /// List published posts by a user.
    pub async fn list_posts(
        &self,
        username: &str,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<PostsResponse> {
        let url = self.client.url(&format!("/users/{}/posts", username));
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
