//! Source: nestjs-upstream/packages/core/interfaces/module-definition.interface.ts.

use crate::core::injector::{DynamicModuleMetadata, ForwardRef};
use crate::core::metadata::ModuleId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleDefinition {
    Type(ModuleId),
    ForwardReference(ForwardRef<ModuleId>),
    DynamicModule(DynamicModuleMetadata),
}

impl From<ModuleId> for ModuleDefinition {
    fn from(value: ModuleId) -> Self {
        Self::Type(value)
    }
}

impl From<ForwardRef<ModuleId>> for ModuleDefinition {
    fn from(value: ForwardRef<ModuleId>) -> Self {
        Self::ForwardReference(value)
    }
}

impl From<DynamicModuleMetadata> for ModuleDefinition {
    fn from(value: DynamicModuleMetadata) -> Self {
        Self::DynamicModule(value)
    }
}
