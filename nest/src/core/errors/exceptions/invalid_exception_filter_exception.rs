//! Source: nestjs-upstream/packages/core/errors/exceptions/invalid-exception-filter.exception.ts.

use crate::core::errors::messages::INVALID_EXCEPTION_FILTER;

use super::RuntimeException;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidExceptionFilterException {
    inner: RuntimeException,
}

impl InvalidExceptionFilterException {
    pub fn new() -> Self {
        Self {
            inner: RuntimeException::new(INVALID_EXCEPTION_FILTER),
        }
    }

    pub fn what(&self) -> &str {
        self.inner.what()
    }
}
