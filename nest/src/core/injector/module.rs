//! Source: nestjs-upstream/packages/core/injector/module.ts.

use crate::common::interfaces::{ProviderDefinition, Scope};
use crate::core::metadata::{
    DependencyMetadata, InjectionToken, ModuleId, ModuleMetadata, ProviderFactoryKind,
    ProviderMetadata, ProviderScope,
};

pub type Module = ModuleMetadata;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleOverride {
    pub module_to_replace: ModuleId,
    pub new_module: ModuleId,
}

pub fn request_provider() -> ProviderMetadata {
    ProviderMetadata::new(InjectionToken::named(super::REQUEST))
        .with_scope(ProviderScope::Request)
        .with_factory_kind(ProviderFactoryKind::Factory)
}

pub fn provider_definition_to_metadata<T>(provider: &ProviderDefinition<T>) -> ProviderMetadata {
    match provider {
        ProviderDefinition::Token(token) => ProviderMetadata::new(token.clone()),
        ProviderDefinition::Class(provider) => {
            let mut metadata = ProviderMetadata::new(provider.provide.clone())
                .with_factory_kind(ProviderFactoryKind::Type)
                .with_dependency(DependencyMetadata::required(provider.use_class.clone()));
            if let Some(scope) = provider.scope {
                metadata = metadata.with_scope(provider_scope_from_common(scope));
            }
            metadata
        }
        ProviderDefinition::Value(provider) => ProviderMetadata::new(provider.provide.clone())
            .with_factory_kind(ProviderFactoryKind::Value),
        ProviderDefinition::Factory(provider) => {
            let mut metadata = ProviderMetadata::new(provider.provide.clone())
                .with_factory_kind(ProviderFactoryKind::Factory);
            if let Some(scope) = provider.scope {
                metadata = metadata.with_scope(provider_scope_from_common(scope));
            }
            for token in &provider.inject {
                metadata = metadata.with_dependency(DependencyMetadata::required(token.clone()));
            }
            metadata
        }
        ProviderDefinition::Existing(provider) => ProviderMetadata::new(provider.provide.clone())
            .with_factory_kind(ProviderFactoryKind::Existing)
            .with_dependency(DependencyMetadata::required(provider.use_existing.clone())),
    }
}

fn provider_scope_from_common(scope: Scope) -> ProviderScope {
    match scope {
        Scope::Default => ProviderScope::Singleton,
        Scope::Transient => ProviderScope::Transient,
        Scope::Request => ProviderScope::Request,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicModuleMetadata {
    pub module: ModuleMetadata,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicModuleBuilder {
    module: ModuleMetadata,
}

impl DynamicModuleBuilder {
    pub fn new(module: ModuleMetadata) -> Self {
        Self { module }
    }

    pub fn import(mut self, module: ModuleId) -> Self {
        self.module.imports.push(module);
        self
    }

    pub fn export(mut self, token: InjectionToken) -> Self {
        self.module.exports.push(token);
        self
    }

    pub fn global(mut self) -> Self {
        self.module.global = true;
        self
    }

    pub fn build(self) -> DynamicModuleMetadata {
        DynamicModuleMetadata {
            module: self.module,
        }
    }
}
