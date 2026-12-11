//! Source: nestjs-upstream/packages/core/errors/exceptions/undefined-module.exception.ts.

use crate::core::errors::messages::undefined_module_message;

use super::RuntimeException;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndefinedModuleException {
    inner: RuntimeException,
}

impl UndefinedModuleException {
    pub fn new(parent_module: Option<&str>, index: usize, scope: &[impl AsRef<str>]) -> Self {
        Self {
            inner: RuntimeException::new(undefined_module_message(parent_module, index, scope)),
        }
    }

    pub fn what(&self) -> &str {
        self.inner.what()
    }
}
