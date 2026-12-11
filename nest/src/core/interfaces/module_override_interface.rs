//! Source: nestjs-upstream/packages/core/interfaces/module-override.interface.ts.

use super::module_definition_interface::ModuleDefinition;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleOverride {
    pub module_to_replace: ModuleDefinition,
    pub new_module: ModuleDefinition,
}

impl ModuleOverride {
    pub fn new(
        module_to_replace: impl Into<ModuleDefinition>,
        new_module: impl Into<ModuleDefinition>,
    ) -> Self {
        Self {
            module_to_replace: module_to_replace.into(),
            new_module: new_module.into(),
        }
    }
}
