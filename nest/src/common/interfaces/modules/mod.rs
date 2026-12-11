//! Port path for upstream `packages/common/interfaces/modules`.

pub mod dynamic_module_interface;
pub mod forward_reference_interface;
pub mod injection_token_interface;
pub mod introspection_result_interface;
pub mod module_metadata_interface;
pub mod nest_module_interface;
pub mod optional_factory_dependency_interface;
pub mod provider_interface;

pub use dynamic_module_interface::DynamicModule;
pub use forward_reference_interface::ForwardReference;
pub use injection_token_interface::InjectionTokenDefinition;
pub use introspection_result_interface::IntrospectionResult;
pub use module_metadata_interface::ModuleMetadataDefinition;
pub use nest_module_interface::NestModule;
pub use optional_factory_dependency_interface::OptionalFactoryDependency;
pub use provider_interface::{
    ClassProvider, ExistingProvider, FactoryProvider, ProviderDefinition, ValueProvider,
};
