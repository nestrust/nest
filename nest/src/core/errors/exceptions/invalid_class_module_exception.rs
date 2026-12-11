//! Source: nestjs-upstream/packages/core/errors/exceptions/invalid-class-module.exception.ts.

use super::RuntimeException;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidClassModuleException {
    inner: RuntimeException,
}

impl InvalidClassModuleException {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            inner: RuntimeException::new(message),
        }
    }

    pub fn what(&self) -> &str {
        self.inner.what()
    }
}
