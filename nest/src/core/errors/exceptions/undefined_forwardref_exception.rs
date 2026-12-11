//! Source: nestjs-upstream/packages/core/errors/exceptions/undefined-forwardref.exception.ts.

use crate::core::errors::messages::undefined_forwardref_message;

use super::RuntimeException;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndefinedForwardRefException {
    inner: RuntimeException,
}

impl UndefinedForwardRefException {
    pub fn new(scope: &[impl AsRef<str>]) -> Self {
        Self {
            inner: RuntimeException::new(undefined_forwardref_message(scope)),
        }
    }

    pub fn what(&self) -> &str {
        self.inner.what()
    }
}
