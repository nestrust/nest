//! In-memory Axum platform adapter scaffold.
//!
//! This root module keeps the public `nest::platform_axum::*` surface stable
//! while implementation lives in files that mirror upstream
//! `packages/platform-express/**` boundaries.

pub mod adapters;
pub mod guards;
pub mod interfaces;
pub mod multer;
pub mod params;

pub use adapters::*;
pub use guards::*;
pub use interfaces::*;
pub use multer::*;
pub use params::*;
