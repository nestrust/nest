//! Source: nestjs-upstream/packages/core/errors/exceptions/invalid-middleware.exception.ts.

use crate::core::errors::messages::invalid_middleware_message;

use super::RuntimeException;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidMiddlewareException {
    inner: RuntimeException,
}

impl InvalidMiddlewareException {
    pub fn new(name: impl AsRef<str>) -> Self {
        Self {
            inner: RuntimeException::new(invalid_middleware_message(name.as_ref())),
        }
    }

    pub fn what(&self) -> &str {
        self.inner.what()
    }
}
