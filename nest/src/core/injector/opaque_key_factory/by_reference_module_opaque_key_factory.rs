//! Source: nestjs-upstream/packages/core/injector/opaque-key-factory/by-reference-module-opaque-key-factory.ts.

use std::collections::HashMap;

use crate::core::metadata::ModuleId;

use super::super::{DynamicModuleOpaqueMetadata, sha256_hex};
use super::interfaces::ModuleOpaqueKeyFactory;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ByReferenceModuleKeyGenerationStrategy {
    #[default]
    Random,
    Shallow,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ByReferenceModuleOpaqueKeyFactory {
    key_generation_strategy: ByReferenceModuleKeyGenerationStrategy,
    module_ids_by_ref: HashMap<String, String>,
}

impl ByReferenceModuleOpaqueKeyFactory {
    pub fn new() -> Self {
        Self {
            key_generation_strategy: ByReferenceModuleKeyGenerationStrategy::Random,
            module_ids_by_ref: HashMap::new(),
        }
    }

    pub fn shallow() -> Self {
        Self {
            key_generation_strategy: ByReferenceModuleKeyGenerationStrategy::Shallow,
            module_ids_by_ref: HashMap::new(),
        }
    }

    pub fn with_strategy(strategy: ByReferenceModuleKeyGenerationStrategy) -> Self {
        Self {
            key_generation_strategy: strategy,
            module_ids_by_ref: HashMap::new(),
        }
    }

    fn get_or_create_module_id(
        &mut self,
        module_cls: &ModuleId,
        dynamic_metadata: Option<&DynamicModuleOpaqueMetadata>,
        original_ref: &str,
    ) -> String {
        if let Some(module_id) = self.module_ids_by_ref.get(original_ref) {
            return module_id.clone();
        }

        let module_id = match self.key_generation_strategy {
            ByReferenceModuleKeyGenerationStrategy::Random => {
                super::super::generate_random_string()
            }
            ByReferenceModuleKeyGenerationStrategy::Shallow => {
                let source = dynamic_metadata.map_or_else(
                    || module_cls.as_str().to_owned(),
                    |metadata| format!("{}{}", module_cls.as_str(), metadata.stringify()),
                );
                format!(
                    "{}:{}",
                    super::super::generate_random_string(),
                    sha256_hex(&source)
                )
            }
        };
        self.module_ids_by_ref
            .insert(original_ref.to_owned(), module_id.clone());
        module_id
    }
}

impl ModuleOpaqueKeyFactory for ByReferenceModuleOpaqueKeyFactory {
    fn create_for_static(&mut self, module_cls: &ModuleId, original_ref: Option<&str>) -> String {
        let original_ref = original_ref.unwrap_or_else(|| module_cls.as_str());
        self.get_or_create_module_id(module_cls, None, original_ref)
    }

    fn create_for_dynamic(
        &mut self,
        module_cls: &ModuleId,
        dynamic_metadata: &DynamicModuleOpaqueMetadata,
        original_ref: &str,
    ) -> String {
        self.get_or_create_module_id(module_cls, Some(dynamic_metadata), original_ref)
    }
}
