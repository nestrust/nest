//! Source: nestjs-upstream/packages/core/errors/exceptions/unknown-dependencies.exception.ts.

use crate::core::errors::messages::{InjectorDependencyContext, unknown_dependencies_message};
use crate::core::metadata::ModuleId;

use super::RuntimeException;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownDependenciesException {
    inner: RuntimeException,
    pub provider_type: String,
    pub context: InjectorDependencyContext,
    pub module_ref: Option<String>,
    pub metadata_id: Option<String>,
}

impl UnknownDependenciesException {
    pub fn new(
        provider_type: impl Into<String>,
        context: InjectorDependencyContext,
        module_ref: Option<&ModuleId>,
        metadata_id: Option<impl Into<String>>,
    ) -> Self {
        let provider_type = provider_type.into();
        Self {
            inner: RuntimeException::new(unknown_dependencies_message(
                &provider_type,
                &context,
                module_ref,
            )),
            provider_type,
            context,
            module_ref: module_ref.map(|module| module.as_str().to_owned()),
            metadata_id: metadata_id.map(Into::into),
        }
    }

    pub fn what(&self) -> &str {
        self.inner.what()
    }
}
