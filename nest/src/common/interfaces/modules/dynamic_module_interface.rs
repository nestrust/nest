//! Port path for upstream `packages/common/interfaces/modules/dynamic-module.interface`.

use super::module_metadata_interface::ModuleMetadataDefinition;
use crate::core::metadata::ModuleId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicModule {
    pub module: ModuleId,
    pub metadata: ModuleMetadataDefinition,
    pub global: bool,
}

impl DynamicModule {
    pub fn new(module: ModuleId) -> Self {
        Self {
            module,
            metadata: ModuleMetadataDefinition::default(),
            global: false,
        }
    }

    pub fn with_metadata(mut self, metadata: ModuleMetadataDefinition) -> Self {
        self.metadata = metadata;
        self
    }

    pub fn global(mut self) -> Self {
        self.global = true;
        self
    }
}
