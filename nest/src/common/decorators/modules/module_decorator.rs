use crate::core::metadata::{
    ControllerMetadata, InjectionToken, ModuleId, ModuleMetadata, ProviderMetadata,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Module {
    pub imports: Vec<ModuleId>,
    pub providers: Vec<ProviderMetadata>,
    pub controllers: Vec<ControllerMetadata>,
    pub exports: Vec<InjectionToken>,
    pub global: bool,
}

impl Module {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_import(mut self, module: ModuleId) -> Self {
        self.imports.push(module);
        self
    }

    pub fn with_provider(mut self, provider: ProviderMetadata) -> Self {
        self.providers.push(provider);
        self
    }

    pub fn with_controller(mut self, controller: ControllerMetadata) -> Self {
        self.controllers.push(controller);
        self
    }

    pub fn with_export(mut self, token: InjectionToken) -> Self {
        self.exports.push(token);
        self
    }

    pub fn metadata_for(self, id: ModuleId) -> ModuleMetadata {
        let mut metadata = ModuleMetadata::new(id);
        metadata.imports = self.imports;
        metadata.providers = self.providers;
        metadata.controllers = self.controllers;
        metadata.exports = self.exports;
        metadata.global = self.global;
        metadata
    }
}
