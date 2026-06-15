use crate::client::{KirkyClient, UploadFile};
use crate::error::Result;
use crate::models::auth::MessageResponse;
use crate::models::comment::{
    CommentResponse, CommentsResponse, CreateCommentRequest, UpdateCommentRequest,
};

pub struct CommentsClient<'a> {
    pub(crate) client: &'a KirkyClient,
}

impl<'a> CommentsClient<'a> {
    /// List top-level comments on a post, each with inline replies.
    pub async fn list(
        &self,
        post_id: &str,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<CommentsResponse> {
        let url = self.client.url(&format!("/posts/{}/comments", post_id));
        self.client
            .execute_authed(|token| {
                self.client
                    .http
                    .get(&url)
                    .bearer_auth(token)
                    .query(&[
                        ("limit", limit.unwrap_or(50).to_string()),
                        ("offset", offset.unwrap_or(0).to_string()),
                    ])
            })
            .await
    }

    /// Add a comment to a post. Set `parent_id` to reply to an existing top-level comment.
    pub async fn create(&self, post_id: &str, req: CreateCommentRequest) -> Result<CommentResponse> {
        let url = self.client.url(&format!("/posts/{}/comments", post_id));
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

    /// Add a comment with an attached image file.
    pub async fn create_with_image(
        &self,
        post_id: &str,
        req: CreateCommentRequest,
        image: UploadFile,
    ) -> Result<CommentResponse> {
        let url = self.client.url(&format!("/posts/{}/comments", post_id));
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

    /// Update the text content of a comment you own.
    pub async fn update(&self, comment_id: &str, content: impl Into<String>) -> Result<CommentResponse> {
        let url = self.client.url(&format!("/comments/{}", comment_id));
        let body = UpdateCommentRequest { content: content.into() };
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

    /// Permanently delete a comment you own (cascades to replies).
    pub async fn delete(&self, comment_id: &str) -> Result<MessageResponse> {
        let url = self.client.url(&format!("/comments/{}", comment_id));
        self.client
            .execute_authed(|token| self.client.http.delete(&url).bearer_auth(token))
            .await
    }

    /// Like a comment.
    pub async fn like(&self, comment_id: &str) -> Result<MessageResponse> {
        let url = self.client.url(&format!("/comments/{}/like", comment_id));
        self.client
            .execute_authed(|token| self.client.http.post(&url).bearer_auth(token))
            .await
    }

    /// Remove a like from a comment.
    pub async fn unlike(&self, comment_id: &str) -> Result<MessageResponse> {
        let url = self.client.url(&format!("/comments/{}/like", comment_id));
        self.client
            .execute_authed(|token| self.client.http.delete(&url).bearer_auth(token))
            .await
    }
}
