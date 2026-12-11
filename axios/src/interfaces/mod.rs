//! Port map for upstream `lib/interfaces/index.ts`.

pub mod http_module_interface;

pub use http_module_interface::{
    HttpModuleAsyncOptions, HttpModuleOptions, HttpModuleOptionsFactory,
};
