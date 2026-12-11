//! Source: nestjs-upstream/packages/core/errors/exceptions/runtime.exception.ts.

use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RuntimeException {
    message: String,
}

impl RuntimeException {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    pub fn what(&self) -> &str {
        &self.message
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for RuntimeException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for RuntimeException {}
