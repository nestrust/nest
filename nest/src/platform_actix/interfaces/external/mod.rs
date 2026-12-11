//! External interfaces ported from upstream `interfaces/external`.

pub mod actix_static_options_interface;
pub mod actix_view_options_interface;

pub use actix_static_options_interface::{
    ActixStaticOptions, ActixStaticSendOptions, ListDir, ListFile, ListOptions, ListOptionsFormat,
};
pub use actix_view_options_interface::{ActixViewEngine, ActixViewOptions};
