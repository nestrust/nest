#[allow(clippy::module_inception)]
#[path = "internal-core-module.rs"]
pub mod internal_core_module;
#[path = "internal-core-module-factory.rs"]
pub mod internal_core_module_factory;
pub use internal_core_module::InternalCoreModule;
