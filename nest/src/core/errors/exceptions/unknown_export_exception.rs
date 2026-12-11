//! Source: nestjs-upstream/packages/core/errors/exceptions/unknown-export.exception.ts.

use crate::core::errors::messages::unknown_export_message;
use crate::core::metadata::InjectionToken;

use super::RuntimeException;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownExportException {
    inner: RuntimeException,
}

impl UnknownExportException {
    pub fn new(token: Option<&InjectionToken>, module: impl AsRef<str>) -> Self {
        Self {
            inner: RuntimeException::new(unknown_export_message(token, module)),
        }
    }

    pub fn what(&self) -> &str {
        self.inner.what()
    }
}
