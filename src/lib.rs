pub mod auth;
pub mod client;
pub mod comments;
pub mod error;
pub mod explore;
pub mod feed;
pub mod images;
pub mod models;
pub mod notifications;
pub mod posts;
pub mod search;
pub mod system;
pub mod users;

pub use client::{KirkyClient, UploadFile};
pub use error::{KirkyError, Result};

// Add system() accessor to KirkyClient without touching client.rs
impl KirkyClient {
    pub fn system(&self) -> system::SystemClient<'_> {
        system::SystemClient { client: self }
    }
}
