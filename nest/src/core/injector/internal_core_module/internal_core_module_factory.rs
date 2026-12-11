//! Source: nestjs-upstream/packages/core/injector/internal-core-module/internal-core-module-factory.ts.

use crate::common::interfaces::{FactoryProvider, ProviderDefinition, ValueProvider};
use crate::core::helpers::HttpAdapterHost;
use crate::core::inspector::InitializeOnPreviewAllowlist;
use crate::core::metadata::InjectionToken;

use super::super::{
    DynamicModuleMetadata, EXTERNAL_CONTEXT_CREATOR, HTTP_ADAPTER_HOST, InternalCoreModule,
    LAZY_MODULE_LOADER, MODULES_CONTAINER, ModuleOverride, NestContainer, SERIALIZED_GRAPH,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InternalCoreModuleFactory;

impl InternalCoreModuleFactory {
    pub fn create<T>(
        _container: &NestContainer,
        _http_adapter_host: &HttpAdapterHost<T>,
        _module_overrides: Option<&[ModuleOverride]>,
    ) -> DynamicModuleMetadata {
        InitializeOnPreviewAllowlist::add(InjectionToken::of::<InternalCoreModule>());
        InternalCoreModule::register::<String>(&[
            ProviderDefinition::Factory(FactoryProvider::new(InjectionToken::named(
                EXTERNAL_CONTEXT_CREATOR,
            ))),
            ProviderDefinition::Factory(FactoryProvider::new(InjectionToken::named(
                MODULES_CONTAINER,
            ))),
            ProviderDefinition::Value(ValueProvider::new(
                InjectionToken::named(HTTP_ADAPTER_HOST),
                HTTP_ADAPTER_HOST.to_owned(),
            )),
            ProviderDefinition::Factory(FactoryProvider::new(InjectionToken::named(
                LAZY_MODULE_LOADER,
            ))),
            ProviderDefinition::Factory(FactoryProvider::new(InjectionToken::named(
                SERIALIZED_GRAPH,
            ))),
        ])
    }
}
