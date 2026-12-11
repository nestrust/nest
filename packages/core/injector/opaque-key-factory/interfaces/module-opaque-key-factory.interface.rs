use crate::interfaces::module_definition_interface::ModuleMetadata;
pub trait ModuleOpaqueKeyFactory: Send + Sync {
    fn createForStatic(&self, module: &ModuleMetadata) -> String;
    fn createForDynamic(&self, module: &ModuleMetadata) -> String;
}
