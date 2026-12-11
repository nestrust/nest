use super::interfaces::module_opaque_key_factory_interface::ModuleOpaqueKeyFactory;
use crate::injector::instance_wrapper::InjectionToken;
use crate::inspector::uuid_factory::UuidFactory;
use crate::interfaces::module_definition_interface::ModuleMetadata;
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Default)]
pub struct DeepHashedModuleOpaqueKeyFactory {
    moduleIdsCache: Mutex<HashMap<InjectionToken, String>>,
    moduleTokenCache: Mutex<HashMap<String, String>>,
}
impl DeepHashedModuleOpaqueKeyFactory {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn getModuleId(&self, module: &ModuleMetadata) -> String {
        self.moduleIdsCache
            .lock()
            .unwrap()
            .entry(module.module.registration.token.clone())
            .or_insert_with(UuidFactory::random_id)
            .clone()
    }
    pub fn getModuleName<'a>(&self, module: &'a ModuleMetadata) -> &'a str {
        &module.module.registration.name
    }
    pub fn getStringifiedOpaqueToken(&self, module: &ModuleMetadata) -> Option<String> {
        // The Rust port requires an explicit canonical fingerprint; cannot inspect closure bytecode.
        module.dynamicFingerprint.as_ref().map(|value| {
            format!(
                "dynamic:{}:{}:{}:{}:{}",
                self.getModuleId(module),
                self.getModuleName(module).len(),
                self.getModuleName(module),
                value.len(),
                value
            )
        })
    }
    fn getUnserializableModuleId(&self, module: &ModuleMetadata) -> String {
        // The definition already carries a process-unique reference identity.
        // No per-dynamic-definition cache is needed.
        module.dynamicIdentity.to_string()
    }
    fn hashString(value: &str) -> String {
        sha256(value.as_bytes())
    }
}
impl ModuleOpaqueKeyFactory for DeepHashedModuleOpaqueKeyFactory {
    fn createForStatic(&self, module: &ModuleMetadata) -> String {
        let key = format!(
            "static:{}:{}",
            self.getModuleId(module),
            self.getModuleName(module)
        );
        self.moduleTokenCache
            .lock()
            .unwrap()
            .entry(key.clone())
            .or_insert_with(|| Self::hashString(&key))
            .clone()
    }
    fn createForDynamic(&self, module: &ModuleMetadata) -> String {
        let value = self.getStringifiedOpaqueToken(module).unwrap_or_else(|| {
            format!(
                "reference:{}:{}:{}:{}",
                self.getModuleId(module),
                self.getModuleName(module).len(),
                self.getModuleName(module),
                self.getUnserializableModuleId(module)
            )
        });
        Self::hashString(&value)
    }
}
pub(crate) fn sha256(data: &[u8]) -> String {
    use sha2::{Digest, Sha256};

    format!("{:x}", Sha256::digest(data))
}
