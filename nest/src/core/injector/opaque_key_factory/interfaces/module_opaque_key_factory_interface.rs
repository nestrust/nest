//! Source: nestjs-upstream/packages/core/injector/opaque-key-factory/interfaces/module-opaque-key-factory.interface.ts.

use crate::core::metadata::ModuleId;

use crate::core::injector::DynamicModuleOpaqueMetadata;

pub trait ModuleOpaqueKeyFactory {
    fn create_for_static(&mut self, module_cls: &ModuleId, original_ref: Option<&str>) -> String;

    fn create_for_dynamic(
        &mut self,
        module_cls: &ModuleId,
        dynamic_metadata: &DynamicModuleOpaqueMetadata,
        original_ref: &str,
    ) -> String;
}
