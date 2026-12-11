//! Source: nestjs-upstream/packages/core/injector/compiler.ts.

use crate::core::metadata::ModuleMetadata;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModuleCompiler;

impl ModuleCompiler {
    pub fn new() -> Self {
        Self
    }

    pub fn compile(&self, metadata: ModuleMetadata) -> ModuleFactory {
        ModuleFactory { metadata }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleFactory {
    metadata: ModuleMetadata,
}

impl ModuleFactory {
    pub fn metadata(&self) -> &ModuleMetadata {
        &self.metadata
    }

    pub fn into_metadata(self) -> ModuleMetadata {
        self.metadata
    }
}
