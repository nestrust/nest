//! Port path for upstream `packages/testing/interfaces/override-module.interface.ts`.

use crate::core::{ModuleId, ModuleMetadata};

use super::super::testing_module_builder::TestingModuleBuilder;

pub struct OverrideModuleBuilder {
    pub(crate) builder: TestingModuleBuilder,
    pub(crate) module: ModuleId,
}

impl OverrideModuleBuilder {
    pub fn new(builder: TestingModuleBuilder, module: ModuleId) -> Self {
        Self { builder, module }
    }

    pub fn use_module(mut self, metadata: ModuleMetadata) -> TestingModuleBuilder {
        self.builder.module_overrides.insert(self.module, metadata);
        self.builder
    }
}
