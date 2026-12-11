//! Source: nestjs-upstream/packages/core/errors/exceptions/unknown-module.exception.ts.

use super::RuntimeException;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownModuleException {
    inner: RuntimeException,
}

impl UnknownModuleException {
    pub fn new(name: impl AsRef<str>) -> Self {
        Self {
            inner: RuntimeException::new(format!(
                "Nest could not select the given module ({})",
                name.as_ref()
            )),
        }
    }

    pub fn what(&self) -> &str {
        self.inner.what()
    }
}
