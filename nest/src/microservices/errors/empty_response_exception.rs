//! Source: nestjs-upstream/packages/microservices/errors/empty-response.exception.ts.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmptyResponseException {
    pub pattern: String,
    pub message: String,
}

impl EmptyResponseException {
    pub fn new(pattern: impl Into<String>) -> Self {
        let pattern = pattern.into();
        Self {
            message: format!(
                "Empty response. There are no subscribers listening to that message (\"{pattern}\")"
            ),
            pattern,
        }
    }
}

impl fmt::Display for EmptyResponseException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for EmptyResponseException {}
