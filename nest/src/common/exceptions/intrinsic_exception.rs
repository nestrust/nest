//! Source: nestjs-upstream/packages/common/exceptions/intrinsic.exception.ts.

use std::fmt;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IntrinsicException {
    pub message: String,
}

impl IntrinsicException {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    pub const fn is_intrinsic(&self) -> bool {
        true
    }
}

impl fmt::Display for IntrinsicException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for IntrinsicException {}
