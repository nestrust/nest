//! Source: nestjs-upstream/packages/core/injector/container.ts.

use std::collections::HashMap;

use crate::core::metadata::{InjectionToken, MetadataRegistry, ModuleMetadata};

use super::{DynamicModuleMetadata, InstanceWrapper, ModulesContainer};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NestContainer {
    modules: ModulesContainer,
    metadata: MetadataRegistry,
    providers: HashMap<InjectionToken, InstanceWrapper>,
}

impl NestContainer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn modules(&self) -> &ModulesContainer {
        &self.modules
    }

    pub fn metadata(&self) -> &MetadataRegistry {
        &self.metadata
    }

    pub fn metadata_mut(&mut self) -> &mut MetadataRegistry {
        &mut self.metadata
    }

    pub fn register_module(&mut self, module: ModuleMetadata) {
        for provider in &module.providers {
            self.providers.insert(
                provider.token.clone(),
                InstanceWrapper::pending(provider.token.clone())
                    .with_scope(provider.scope)
                    .with_factory_kind(provider.factory_kind)
                    .with_dependencies(provider.dependencies.iter().map(|dep| dep.token.clone())),
            );
        }
        self.modules.add_module(module.clone());
        self.metadata.register_module(module);
    }

    pub fn register_dynamic_module(&mut self, module: DynamicModuleMetadata) {
        self.register_module(module.module);
    }

    pub fn register_value(&mut self, token: InjectionToken) {
        self.providers
            .insert(token.clone(), InstanceWrapper::resolved(token));
    }

    pub fn get_provider(&self, token: &InjectionToken) -> Option<&InstanceWrapper> {
        self.providers.get(token)
    }

    pub fn get_provider_mut(&mut self, token: &InjectionToken) -> Option<&mut InstanceWrapper> {
        self.providers.get_mut(token)
    }

    pub fn contains_provider(&self, token: &InjectionToken) -> bool {
        self.providers.contains_key(token)
    }

    pub fn provider_tokens(&self) -> impl Iterator<Item = &InjectionToken> {
        self.providers.keys()
    }
}
