//! Source: nestjs-upstream/packages/core/injector/opaque-key-factory/deep-hashed-module-opaque-key-factory.ts.

use std::collections::HashMap;
use std::time::Instant;

use crate::core::metadata::ModuleId;

use super::super::{DynamicModuleOpaqueMetadata, OpaqueTokenValue, sha256_hex};
use super::interfaces::ModuleOpaqueKeyFactory;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeepHashedModuleOpaqueKeyFactory {
    module_ids_cache: HashMap<ModuleId, String>,
    module_token_cache: HashMap<String, String>,
    last_serialization_warning: Option<String>,
}

impl DeepHashedModuleOpaqueKeyFactory {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create_for_static(&mut self, module_cls: &ModuleId) -> String {
        let module_id = self.get_module_id(module_cls);
        let module_name = self.get_module_name(module_cls);
        let key = format!("{module_id}_{module_name}");
        if let Some(token) = self.module_token_cache.get(&key) {
            return token.clone();
        }

        let hash = sha256_hex(&key);
        self.module_token_cache.insert(key, hash.clone());
        hash
    }

    pub fn create_for_dynamic(
        &mut self,
        module_cls: &ModuleId,
        dynamic_metadata: &DynamicModuleOpaqueMetadata,
    ) -> String {
        let module_id = self.get_module_id(module_cls);
        let module_name = self.get_module_name(module_cls);
        let opaque_token = OpaqueTokenValue::object([
            ("id", OpaqueTokenValue::String(module_id)),
            ("module", OpaqueTokenValue::String(module_name.clone())),
            ("dynamic", dynamic_metadata.value.clone()),
        ]);
        let start = Instant::now();
        let opaque_token_string = self.get_stringified_opaque_token(Some(&opaque_token));
        let time_spent = start.elapsed();
        if time_spent.as_millis() > 10 {
            self.last_serialization_warning = Some(format!(
                "The module \"{module_name}\" is taking {:.2}ms to serialize, this may be caused by larger objects statically assigned to the module. Consider changing the \"moduleIdGeneratorAlgorithm\" option to \"reference\" to improve the performance.",
                time_spent.as_secs_f64() * 1000.0
            ));
        }
        sha256_hex(&opaque_token_string)
    }

    pub fn get_stringified_opaque_token(&self, opaque_token: Option<&OpaqueTokenValue>) -> String {
        opaque_token.map_or_else(String::new, OpaqueTokenValue::stringify)
    }

    pub fn get_module_id(&mut self, metatype: &ModuleId) -> String {
        if let Some(module_id) = self.module_ids_cache.get(metatype) {
            return module_id.clone();
        }
        let module_id = super::super::generate_random_string();
        self.module_ids_cache
            .insert(metatype.clone(), module_id.clone());
        module_id
    }

    pub fn get_module_name(&self, metatype: &ModuleId) -> String {
        metatype.as_str().to_owned()
    }

    pub fn last_serialization_warning(&self) -> Option<&str> {
        self.last_serialization_warning.as_deref()
    }
}

impl ModuleOpaqueKeyFactory for DeepHashedModuleOpaqueKeyFactory {
    fn create_for_static(&mut self, module_cls: &ModuleId, _original_ref: Option<&str>) -> String {
        DeepHashedModuleOpaqueKeyFactory::create_for_static(self, module_cls)
    }

    fn create_for_dynamic(
        &mut self,
        module_cls: &ModuleId,
        dynamic_metadata: &DynamicModuleOpaqueMetadata,
        _original_ref: &str,
    ) -> String {
        DeepHashedModuleOpaqueKeyFactory::create_for_dynamic(self, module_cls, dynamic_metadata)
    }
}
