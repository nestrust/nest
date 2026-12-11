//! Actix interfaces mapped from upstream `packages/platform-fastify/interfaces`.

use crate::common::interfaces::{CorsOptions, VersionValue, VersioningOptions};
use serde_json::Value as JsonValue;

pub mod external;
pub mod nest_actix_application_interface;
pub mod nest_actix_body_parser_options_interface;

pub use external::{ActixStaticOptions, ActixViewOptions};
pub use nest_actix_application_interface::NestActixApplication;
pub use nest_actix_body_parser_options_interface::{
    ActixBodyParserKind, NestActixBodyParserOptions,
};

pub type ActixCorsOptions = CorsOptions;
pub type ActixPluginName = String;
pub type ActixRegisterOptions = JsonValue;
pub type ActixInjectOptions = JsonValue;
pub type ActixInjectResponse = JsonValue;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActixListenOptions {
    pub port: Option<u16>,
    pub host: Option<String>,
    pub path: Option<String>,
    pub backlog: Option<u32>,
}

impl ActixListenOptions {
    pub fn port(port: u16) -> Self {
        Self {
            port: Some(port),
            host: None,
            path: None,
            backlog: None,
        }
    }

    pub fn with_host(mut self, host: impl Into<String>) -> Self {
        self.host = Some(host.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActixVersionRegistration {
    pub handler: String,
    pub version: VersionValue,
    pub versioning_options: VersioningOptions,
}
