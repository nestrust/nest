//! Source: nestjs-upstream/packages/core/errors/exceptions/unknown-element.exception.ts.

use super::RuntimeException;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownElementException {
    inner: RuntimeException,
}

impl UnknownElementException {
    pub fn new(name: impl AsRef<str>) -> Self {
        Self {
            inner: RuntimeException::new(format!(
                "Nest could not find {} element (this provider does not exist in the current context)",
                name.as_ref()
            )),
        }
    }

    pub fn what(&self) -> &str {
        self.inner.what()
    }
}
