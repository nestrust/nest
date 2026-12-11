//! Port map for upstream `src/throttler.exception.ts`.

use thiserror::Error;

pub const throttlerMessage: &str = "ThrottlerException: Too Many Requests";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThrottlerException {
    pub message: String,
    pub status: u16,
}

impl ThrottlerException {
    pub fn new(message: Option<impl Into<String>>) -> Self {
        Self {
            message: message
                .map(Into::into)
                .unwrap_or_else(|| throttlerMessage.to_string()),
            status: 429,
        }
    }
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[error("{message}")]
pub struct ThrottlerError {
    pub message: String,
    pub status: u16,
}

impl From<ThrottlerException> for ThrottlerError {
    fn from(value: ThrottlerException) -> Self {
        Self {
            message: value.message,
            status: value.status,
        }
    }
}
