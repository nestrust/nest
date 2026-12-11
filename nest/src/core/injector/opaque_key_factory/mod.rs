//! 1-1 opaque key factory modules for `packages/core/injector/opaque-key-factory`.

pub mod by_reference_module_opaque_key_factory;
pub mod deep_hashed_module_opaque_key_factory;
pub mod interfaces;

pub use by_reference_module_opaque_key_factory::{
    ByReferenceModuleKeyGenerationStrategy, ByReferenceModuleOpaqueKeyFactory,
};
pub use deep_hashed_module_opaque_key_factory::DeepHashedModuleOpaqueKeyFactory;
pub use interfaces::ModuleOpaqueKeyFactory;
