//! Source: nestjs-upstream/packages/microservices/errors/invalid-json-format.exception.ts.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidJsonFormatException {
    pub source_message: String,
    pub data: String,
}

impl InvalidJsonFormatException {
    pub fn new(source_message: impl Into<String>, data: impl Into<String>) -> Self {
        Self {
            source_message: source_message.into(),
            data: data.into(),
        }
    }
}

impl fmt::Display for InvalidJsonFormatException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "Could not parse JSON: {}\nRequest data: {}",
            self.source_message, self.data
        )
    }
}

impl std::error::Error for InvalidJsonFormatException {}
