//! Source: nestjs-upstream/packages/core/injector/internal-core-module/internal-core-module.ts.

use crate::common::interfaces::ProviderDefinition;
use crate::core::metadata::{
    DependencyMetadata, InjectionToken, ModuleId, ModuleMetadata, ProviderFactoryKind,
    ProviderMetadata,
};
use crate::core::services::Reflector;

use super::super::{
    DynamicModuleMetadata, INQUIRER, REFLECTOR, REQUEST, inquirer_provider,
    provider_definition_to_metadata, request_provider,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InternalCoreModule;

impl InternalCoreModule {
    pub fn module_metadata() -> ModuleMetadata {
        ModuleMetadata::new(ModuleId::of::<InternalCoreModule>())
            .global()
            .with_provider(ProviderMetadata::new(InjectionToken::of::<Reflector>()))
            .with_provider(
                ProviderMetadata::new(InjectionToken::named(REFLECTOR))
                    .with_factory_kind(ProviderFactoryKind::Existing)
                    .with_dependency(DependencyMetadata::required(
                        InjectionToken::of::<Reflector>(),
                    )),
            )
            .with_provider(request_provider())
            .with_provider(inquirer_provider())
            .with_export(InjectionToken::of::<Reflector>())
            .with_export(InjectionToken::named(REFLECTOR))
            .with_export(InjectionToken::named(REQUEST))
            .with_export(InjectionToken::named(INQUIRER))
    }

    pub fn register<T>(providers: &[ProviderDefinition<T>]) -> DynamicModuleMetadata {
        let mut module = Self::module_metadata();
        for provider in providers {
            let metadata = provider_definition_to_metadata(provider);
            module.exports.push(metadata.token.clone());
            module.providers.push(metadata);
        }
        DynamicModuleMetadata { module }
    }
}
