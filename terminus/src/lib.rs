//! Rust port of `@nestjs/terminus`.
//!
//! Source baseline: `terminus-upstream` package `@nestjs/terminus` 11.1.1.
//! No Rust crate named `terminus` provides Nest Terminus-compatible health
//! checks, so this crate ports the upstream module shape directly.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub mod errors;
pub mod graceful_shutdown_timeout;
pub mod health_check;
pub mod health_indicator;
pub mod terminus_constants;
pub mod terminus_module;
pub mod terminus_options_interface;
pub mod terminus_providers;
pub mod utils;

pub use errors::*;
pub use graceful_shutdown_timeout::*;
pub use health_check::*;
pub use health_indicator::*;
pub use terminus_constants::*;
pub use terminus_module::*;
pub use terminus_options_interface::*;
pub use terminus_providers::*;
