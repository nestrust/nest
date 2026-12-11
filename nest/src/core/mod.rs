//! Minimal scaffold for the Nest core package.
//!
//! Constants in this module are ported from upstream
//! `packages/core/constants.ts`.

use crate::common::constants::EnhancerSubtype;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoreMessages {
    pub application_start: &'static str,
    pub application_ready: &'static str,
    pub microservice_ready: &'static str,
    pub unknown_exception_message: &'static str,
    pub error_during_shutdown: &'static str,
    pub call_listen_first: &'static str,
}

pub const MESSAGES: CoreMessages = CoreMessages {
    application_start: "Starting Nest application...",
    application_ready: "Nest application successfully started",
    microservice_ready: "Nest microservice successfully started",
    unknown_exception_message: "Internal server error",
    error_during_shutdown: "Error happened during shutdown",
    call_listen_first: "app.listen() needs to be called before calling app.getUrl()",
};

pub const APP_INTERCEPTOR: &str = "APP_INTERCEPTOR";
pub const APP_PIPE: &str = "APP_PIPE";
pub const APP_GUARD: &str = "APP_GUARD";
pub const APP_FILTER: &str = "APP_FILTER";

pub const ENHANCER_TOKEN_TO_SUBTYPE_MAP: [(&str, EnhancerSubtype); 4] = [
    (APP_GUARD, EnhancerSubtype::Guard),
    (APP_INTERCEPTOR, EnhancerSubtype::Interceptor),
    (APP_PIPE, EnhancerSubtype::Pipe),
    (APP_FILTER, EnhancerSubtype::Filter),
];

pub fn enhancer_subtype_for_token(token: &str) -> Option<EnhancerSubtype> {
    ENHANCER_TOKEN_TO_SUBTYPE_MAP
        .iter()
        .find_map(|(enhancer_token, subtype)| (*enhancer_token == token).then_some(*subtype))
}

pub mod adapters;
pub mod application_config;
pub mod discovery;
pub mod errors;
pub mod exceptions;
pub mod guards;
pub mod helpers;
pub mod hooks;
pub mod injector;
pub mod inspector;
pub mod interceptors;
pub mod interfaces;
pub mod metadata;
pub mod middleware;
pub mod nest_application;
pub mod nest_application_context;
pub mod nest_core;
pub mod nest_factory;
pub mod pipes;
pub mod repl;
pub mod router;
pub mod scanner;
pub mod services;

pub use application_config::ApplicationConfig;
pub use injector::{
    ByReferenceModuleKeyGenerationStrategy, ByReferenceModuleOpaqueKeyFactory, CONTROLLER_ID_KEY,
    ContextId, DeepHashedModuleOpaqueKeyFactory, DynamicModuleOpaqueMetadata, HostCollection,
    InstanceLink, InstanceLinksGetOptions, InstanceLinksHost, InstanceLinksLookup,
    InstanceLoadReport, InstanceLoader, InternalCoreModule, InternalCoreModuleFactory,
    InternalProvidersStorage, LazyModuleDefinition, LazyModuleLoadResult, LazyModuleLoader,
    LazyModuleLoaderLoadOptions, ModuleOpaqueKeyFactory, ModuleOverride, ModuleRef,
    OpaqueTokenValue, STATIC_CONTEXT, STATIC_CONTEXT_ID,
};
pub use metadata::{
    ControllerMetadata, DependencyMetadata, EnhancerMetadata, HandlerId, InjectionToken,
    MetadataRegistry, MetadataScanner, MethodMetadata, ModuleId, ModuleMetadata, PrototypeMetadata,
    ProviderFactoryKind, ProviderMetadata, ProviderScope, RedirectMetadata, RequestMethod,
    RouteHeaderMetadata, RouteMetadata, RouteParamMetadata, RouteParamSource,
};
pub use nest_application::NestApplication;
pub use nest_application_context::NestApplicationContext;
pub use nest_core::{
    NestContextId, NestInMemoryModuleRef, NestInMemoryModulesContainer,
    NestInMemoryRequestContextRegistry, NestInstanceWrapper, NestModuleId, NestModuleMetadata,
    NestModuleRef, NestModulesContainer, NestModulesIntrospection, NestProviderDescriptor,
    NestProviderScope, NestProviderToken, NestProviderWrapper, NestRequestContextRegistry,
};
pub use nest_factory::NestFactory;
pub use scanner::{CompiledModule, DependenciesScanner, ModuleCompiler};
pub use services::{CreateDecoratorOptions, ReflectableDecorator, Reflector, ReflectorValue};

#[cfg(test)]
mod tests {
    use super::{
        APP_FILTER, APP_GUARD, APP_INTERCEPTOR, APP_PIPE, MESSAGES, enhancer_subtype_for_token,
    };
    use crate::common::constants::EnhancerSubtype;

    #[test]
    fn core_messages_match_upstream_constants() {
        assert_eq!(MESSAGES.application_start, "Starting Nest application...");
        assert_eq!(
            MESSAGES.call_listen_first,
            "app.listen() needs to be called before calling app.getUrl()"
        );
        assert_eq!(MESSAGES.unknown_exception_message, "Internal server error");
    }

    #[test]
    fn enhancer_tokens_map_to_upstream_subtypes() {
        assert_eq!(
            enhancer_subtype_for_token(APP_GUARD),
            Some(EnhancerSubtype::Guard)
        );
        assert_eq!(
            enhancer_subtype_for_token(APP_INTERCEPTOR),
            Some(EnhancerSubtype::Interceptor)
        );
        assert_eq!(
            enhancer_subtype_for_token(APP_PIPE),
            Some(EnhancerSubtype::Pipe)
        );
        assert_eq!(
            enhancer_subtype_for_token(APP_FILTER),
            Some(EnhancerSubtype::Filter)
        );
        assert_eq!(enhancer_subtype_for_token("UNKNOWN"), None);
    }
}
