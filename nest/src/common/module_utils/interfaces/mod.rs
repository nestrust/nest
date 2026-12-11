//! Port path for upstream `packages/common/module-utils/interfaces`.

pub mod configurable_module_async_options_interface;
pub mod configurable_module_cls_interface;
pub mod configurable_module_host_interface;

pub use configurable_module_async_options_interface::ConfigurableModuleAsyncOptions;
pub use configurable_module_cls_interface::{
    ConfigurableModuleClass, ConfigurableModuleOptionsFactory, DynamicModuleDefinition,
    InjectionTokenOrOptional, ModuleOptions, ModuleUtilsProvider, OptionalFactoryDependency,
    TransformModuleDefinition,
};
pub use configurable_module_host_interface::{ConfigurableModuleHost, TypeProxy, TypeProxyError};
