//! Source: nestjs-upstream/packages/microservices/errors/invalid-message.exception.ts.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidMessageException {
    pub message: String,
}

impl InvalidMessageException {
    pub fn new() -> Self {
        Self {
            message: "The invalid data or message pattern (undefined/null)".to_owned(),
        }
    }
}

impl Default for InvalidMessageException {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for InvalidMessageException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for InvalidMessageException {}
