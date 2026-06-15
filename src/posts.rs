use crate::client::{KirkyClient, UploadFile};
use crate::error::Result;
use crate::models::auth::MessageResponse;
use crate::models::post::{
    CreatePostRequest, PostResponse, PostsResponse, UpdatePostRequest,
};

pub struct PostsClient<'a> {
    pub(crate) client: &'a KirkyClient,
}

impl<'a> PostsClient<'a> {
    /// List all published posts across the platform, newest first.
    pub async fn list(&self, limit: Option<u32>, offset: Option<u32>) -> Result<PostsResponse> {
        let url = self.client.url("/posts");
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

    /// List the authenticated user's posts, including drafts.
    pub async fn list_mine(
        &self,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<PostsResponse> {
        let url = self.client.url("/posts/mine");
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

    /// List the authenticated user's bookmarked posts.
    pub async fn list_bookmarks(
        &self,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<PostsResponse> {
        let url = self.client.url("/posts/bookmarks");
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

    /// Get a single published post by ID.
    pub async fn get(&self, id: &str) -> Result<PostResponse> {
        let url = self.client.url(&format!("/posts/{}", id));
        self.client
            .execute_authed(|token| self.client.http.get(&url).bearer_auth(token))
            .await
    }

    /// Create a post. Hashtags are parsed from `content` automatically.
    pub async fn create(&self, req: CreatePostRequest) -> Result<PostResponse> {
        let url = self.client.url("/posts");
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

    /// Create a post with an attached image file.
    pub async fn create_with_image(
        &self,
        req: CreatePostRequest,
        image: UploadFile,
    ) -> Result<PostResponse> {
        let url = self.client.url("/posts");
        let req_json = serde_json::to_value(&req).unwrap();

        self.client
            .execute_authed(|token| {
                let mut form = reqwest::multipart::Form::new();

                if let Some(obj) = req_json.as_object() {
                    for (k, v) in obj {
                        if !v.is_null() {
                            let val = v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string());
                            form = form.text(k.clone(), val);
                        }
                    }
                }

                let part = reqwest::multipart::Part::bytes(image.bytes.clone())
                    .file_name(image.filename.clone())
                    .mime_str(&image.content_type)
                    .unwrap();
                form = form.part("imageFile", part);

                self.client
                    .http
                    .post(&url)
                    .bearer_auth(token)
                    .multipart(form)
            })
            .await
    }

    /// Update a post you own. All fields are optional.
    pub async fn update(&self, id: &str, req: UpdatePostRequest) -> Result<PostResponse> {
        let url = self.client.url(&format!("/posts/{}", id));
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

    /// Update a post with a new image file.
    pub async fn update_with_image(
        &self,
        id: &str,
        req: UpdatePostRequest,
        image: UploadFile,
    ) -> Result<PostResponse> {
        let url = self.client.url(&format!("/posts/{}", id));
        let req_json = serde_json::to_value(&req).unwrap();

        self.client
            .execute_authed(|token| {
                let mut form = reqwest::multipart::Form::new();

                if let Some(obj) = req_json.as_object() {
                    for (k, v) in obj {
                        if !v.is_null() {
                            let val = v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string());
                            form = form.text(k.clone(), val);
                        }
                    }
                }

                let part = reqwest::multipart::Part::bytes(image.bytes.clone())
                    .file_name(image.filename.clone())
                    .mime_str(&image.content_type)
                    .unwrap();
                form = form.part("imageFile", part);

                self.client
                    .http
                    .patch(&url)
                    .bearer_auth(token)
                    .multipart(form)
            })
            .await
    }

    /// Permanently delete a post you own.
    pub async fn delete(&self, id: &str) -> Result<MessageResponse> {
        let url = self.client.url(&format!("/posts/{}", id));
        self.client
            .execute_authed(|token| self.client.http.delete(&url).bearer_auth(token))
            .await
    }

    /// Like a post.
    pub async fn like(&self, id: &str) -> Result<MessageResponse> {
        let url = self.client.url(&format!("/posts/{}/like", id));
        self.client
            .execute_authed(|token| self.client.http.post(&url).bearer_auth(token))
            .await
    }

    /// Remove a like from a post.
    pub async fn unlike(&self, id: &str) -> Result<MessageResponse> {
        let url = self.client.url(&format!("/posts/{}/like", id));
        self.client
            .execute_authed(|token| self.client.http.delete(&url).bearer_auth(token))
            .await
    }

    /// Repost a post. You cannot repost your own posts.
    pub async fn repost(&self, id: &str) -> Result<MessageResponse> {
        let url = self.client.url(&format!("/posts/{}/repost", id));
        self.client
            .execute_authed(|token| self.client.http.post(&url).bearer_auth(token))
            .await
    }

    /// Remove a repost.
    pub async fn remove_repost(&self, id: &str) -> Result<MessageResponse> {
        let url = self.client.url(&format!("/posts/{}/repost", id));
        self.client
            .execute_authed(|token| self.client.http.delete(&url).bearer_auth(token))
            .await
    }

    /// Bookmark a post.
    pub async fn bookmark(&self, id: &str) -> Result<MessageResponse> {
        let url = self.client.url(&format!("/posts/{}/bookmark", id));
        self.client
            .execute_authed(|token| self.client.http.post(&url).bearer_auth(token))
            .await
    }

    /// Remove a bookmark.
    pub async fn remove_bookmark(&self, id: &str) -> Result<MessageResponse> {
        let url = self.client.url(&format!("/posts/{}/bookmark", id));
        self.client
            .execute_authed(|token| self.client.http.delete(&url).bearer_auth(token))
            .await
    }
}
