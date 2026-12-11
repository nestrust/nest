//! Source: nestjs-upstream/packages/core/errors/exceptions/invalid-middleware-configuration.exception.ts.

use crate::core::errors::messages::INVALID_MIDDLEWARE_CONFIGURATION;

use super::RuntimeException;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidMiddlewareConfigurationException {
    inner: RuntimeException,
}

impl InvalidMiddlewareConfigurationException {
    pub fn new() -> Self {
        Self {
            inner: RuntimeException::new(INVALID_MIDDLEWARE_CONFIGURATION),
        }
    }

    pub fn what(&self) -> &str {
        self.inner.what()
    }
}
