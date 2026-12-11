#[path = "constants.rs"]
pub mod constants;
#[path = "instance-links-host.rs"]
pub mod instance_links_host;
#[path = "instance-wrapper.rs"]
pub mod instance_wrapper;
#[path = "module.rs"]
pub mod module;
#[path = "modules-container.rs"]
pub mod modules_container;
#[path = "settlement-signal.rs"]
pub mod settlement_signal;
pub mod helpers {
    #[path = "is-debug-mode.util.rs"]
    pub mod is_debug_mode_util;
    #[path = "provider-classifier.rs"]
    pub mod provider_classifier;
    #[path = "silent-logger.rs"]
    pub mod silent_logger;
}
#[path = "inquirer/index.rs"]
pub mod inquirer;
#[path = "topology-tree/topology-tree.rs"]
pub mod topology_tree;

pub use inquirer::INQUIRER;
pub use instance_wrapper::{ContextId, HostComponentInfo};
pub use modules_container::ModulesContainer;

#[path = "opaque-key-factory"]
pub mod opaque_key_factory {
    pub mod interfaces {
        #[path = "module-opaque-key-factory.interface.rs"]
        pub mod module_opaque_key_factory_interface;
    }
    #[path = "by-reference-module-opaque-key-factory.rs"]
    pub mod by_reference_module_opaque_key_factory;
    #[path = "deep-hashed-module-opaque-key-factory.rs"]
    pub mod deep_hashed_module_opaque_key_factory;
}

#[path = "compiler.rs"]
pub mod compiler;

#[path = "internal-providers-storage.rs"]
pub mod internal_providers_storage;

#[path = "container.rs"]
pub mod container;

#[allow(clippy::module_inception)] // Exact upstream path: injector/injector.ts
#[path = "injector.rs"]
pub mod injector;

#[path = "instance-loader.rs"]
pub mod instance_loader;

#[path = "abstract-instance-resolver.rs"]
pub mod abstract_instance_resolver;

#[path = "module-ref.rs"]
pub mod module_ref;

#[path = "internal-core-module/index.rs"]
pub mod internal_core_module;

#[path = "lazy-module-loader"]
pub mod lazy_module_loader {
    #[allow(clippy::module_inception)]
    #[path = "lazy-module-loader.rs"]
    pub mod lazy_module_loader;
    #[path = "lazy-module-loader-options.interface.rs"]
    pub mod lazy_module_loader_options_interface;
    pub use lazy_module_loader::LazyModuleLoader;
}

// Native equivalents of the upstream injector barrel exports.
pub use container::{ContextOptions, GraphReadGuard, NestContainer};
pub use lazy_module_loader::LazyModuleLoader;
pub use module_ref::{ModuleRef, ModuleRefGetOrResolveOpts};
