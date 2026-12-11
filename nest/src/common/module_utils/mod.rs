//! Module utilities ported from upstream `packages/common/module-utils`.

pub mod configurable_module_builder;
pub mod constants;
pub mod interfaces;
pub mod utils;

pub use configurable_module_builder::{
    ConfigurableModuleBuilder, ConfigurableModuleBuilderOptions,
};
pub use constants::{
    ASYNC_METHOD_SUFFIX, ASYNC_OPTIONS_METADATA_KEYS, CONFIGURABLE_MODULE_ID,
    DEFAULT_FACTORY_CLASS_METHOD_KEY, DEFAULT_METHOD_KEY,
};
pub use interfaces::{
    ConfigurableModuleAsyncOptions, ConfigurableModuleClass, ConfigurableModuleHost,
    ConfigurableModuleOptionsFactory, DynamicModuleDefinition, InjectionTokenOrOptional,
    ModuleOptions, ModuleUtilsProvider, OptionalFactoryDependency, TransformModuleDefinition,
    TypeProxy, TypeProxyError,
};
pub use utils::{
    construct_injection_token_string, generate_options_injection_token,
    generate_options_injection_token_string, get_injection_providers,
};
