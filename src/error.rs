use thiserror::Error;

#[derive(Debug, Error)]
pub enum KirkyError {
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("API error ({status}): {message}")]
    Api { status: u16, message: String },

    #[error("not authenticated — call auth().login() first")]
    Unauthenticated,

    #[error("session expired — refresh token is invalid, re-authenticate")]
    SessionExpired,
}

pub type Result<T> = std::result::Result<T, KirkyError>;
