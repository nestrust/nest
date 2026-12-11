//! 1-1 lazy module loader modules for `packages/core/injector/lazy-module-loader`.

pub mod lazy_module_loader;
pub mod lazy_module_loader_options_interface;

pub use lazy_module_loader::{LazyModuleDefinition, LazyModuleLoadResult, LazyModuleLoader};
pub use lazy_module_loader_options_interface::LazyModuleLoaderLoadOptions;
