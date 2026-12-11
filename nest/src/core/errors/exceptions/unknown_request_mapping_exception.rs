//! Source: nestjs-upstream/packages/core/errors/exceptions/unknown-request-mapping.exception.ts.

use crate::core::errors::messages::unknown_request_mapping;

use super::RuntimeException;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownRequestMappingException {
    inner: RuntimeException,
}

impl UnknownRequestMappingException {
    pub fn new(class_name: Option<&str>) -> Self {
        Self {
            inner: RuntimeException::new(unknown_request_mapping(class_name)),
        }
    }

    pub fn what(&self) -> &str {
        self.inner.what()
    }
}
