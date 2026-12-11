//! Source: nestjs-upstream/packages/core/errors/exceptions/invalid-class.exception.ts.

use crate::core::errors::messages::invalid_class_message;

use super::RuntimeException;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidClassException {
    inner: RuntimeException,
}

impl InvalidClassException {
    pub fn new(value: impl AsRef<str>) -> Self {
        Self {
            inner: RuntimeException::new(invalid_class_message(value)),
        }
    }

    pub fn what(&self) -> &str {
        self.inner.what()
    }
}
