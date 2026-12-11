//! Port path for upstream `packages/common/interfaces/modules/module-metadata.interface`.

use crate::core::metadata::{InjectionToken, ModuleId};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModuleMetadataDefinition {
    pub imports: Vec<ModuleId>,
    pub controllers: Vec<InjectionToken>,
    pub providers: Vec<InjectionToken>,
    pub exports: Vec<InjectionToken>,
}

impl ModuleMetadataDefinition {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_import(mut self, module: ModuleId) -> Self {
        self.imports.push(module);
        self
    }

    pub fn with_controller(mut self, controller: InjectionToken) -> Self {
        self.controllers.push(controller);
        self
    }

    pub fn with_provider(mut self, provider: InjectionToken) -> Self {
        self.providers.push(provider);
        self
    }

    pub fn with_export(mut self, exported: InjectionToken) -> Self {
        self.exports.push(exported);
        self
    }
}
