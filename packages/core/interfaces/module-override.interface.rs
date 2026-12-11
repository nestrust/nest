use super::module_definition_interface::ModuleDefinition;
#[derive(Clone)]
pub struct ModuleOverride {
    pub moduleToReplace: ModuleDefinition,
    pub newModule: ModuleDefinition,
}
