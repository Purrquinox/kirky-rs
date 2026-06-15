use crate::client::{KirkyClient, UploadFile};
use crate::error::Result;
use crate::models::UploadResponse;

#[derive(Debug, Clone, Copy)]
pub enum ImageDirectory {
    ProfilePicture,
    BannerImage,
    PostImage,
}

impl ImageDirectory {
    fn as_str(self) -> &'static str {
        match self {
            Self::ProfilePicture => "ProfilePicture",
            Self::BannerImage => "BannerImage",
            Self::PostImage => "PostImage",
        }
    }
}

pub struct ImagesClient<'a> {
    pub(crate) client: &'a KirkyClient,
}

impl<'a> ImagesClient<'a> {
    /// Upload an image to the Kirky CDN and return its URL.
    ///
    /// Use `directory` to classify the image. The returned URL can be passed to any endpoint
    /// that accepts an image URL field.
    pub async fn upload(
        &self,
        file: UploadFile,
        directory: ImageDirectory,
    ) -> Result<UploadResponse> {
        let url = self.client.url("/images/upload");
        let dir = directory.as_str();

        self.client
            .execute_authed(|token| {
                let part = reqwest::multipart::Part::bytes(file.bytes.clone())
                    .file_name(file.filename.clone())
                    .mime_str(&file.content_type)
                    .unwrap();
                let form = reqwest::multipart::Form::new().part("file", part);

                self.client
                    .http
                    .post(&url)
                    .bearer_auth(token)
                    .query(&[("directory", dir)])
                    .multipart(form)
            })
            .await
    }
}
