//! Configurable module async options interface.

use super::configurable_module_cls_interface::{
    InjectionTokenOrOptional, ModuleOptions, ModuleUtilsProvider,
};
use crate::core::metadata::{InjectionToken, ModuleId};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConfigurableModuleAsyncOptions {
    pub imports: Vec<ModuleId>,
    pub use_existing: Option<InjectionToken>,
    pub use_class: Option<InjectionToken>,
    pub use_factory: Option<String>,
    pub inject: Vec<InjectionTokenOrOptional>,
    pub provide_injection_tokens_from: Vec<ModuleUtilsProvider>,
    pub extras: ModuleOptions,
}

impl ConfigurableModuleAsyncOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_import(mut self, module: ModuleId) -> Self {
        self.imports.push(module);
        self
    }

    pub fn with_use_existing(mut self, token: InjectionToken) -> Self {
        self.use_existing = Some(token);
        self
    }

    pub fn with_use_class(mut self, token: InjectionToken) -> Self {
        self.use_class = Some(token);
        self
    }

    pub fn with_use_factory(mut self, factory: impl Into<String>) -> Self {
        self.use_factory = Some(factory.into());
        self
    }

    pub fn with_inject(mut self, token: impl Into<InjectionTokenOrOptional>) -> Self {
        self.inject.push(token.into());
        self
    }

    pub fn with_provide_injection_tokens_from(mut self, provider: ModuleUtilsProvider) -> Self {
        self.provide_injection_tokens_from.push(provider);
        self
    }

    pub fn with_extra(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.extras.insert(key.into(), value.into());
        self
    }
}
