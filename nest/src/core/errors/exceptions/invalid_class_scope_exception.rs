//! Source: nestjs-upstream/packages/core/errors/exceptions/invalid-class-scope.exception.ts.

use crate::core::errors::messages::invalid_class_scope_message;

use super::RuntimeException;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidClassScopeException {
    inner: RuntimeException,
}

impl InvalidClassScopeException {
    pub fn new(name: Option<&str>) -> Self {
        Self {
            inner: RuntimeException::new(invalid_class_scope_message(name)),
        }
    }

    pub fn what(&self) -> &str {
        self.inner.what()
    }
}
