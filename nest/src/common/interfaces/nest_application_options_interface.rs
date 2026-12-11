//! Port path for upstream `packages/common/interfaces/nest-application-options.interface`.

use super::external::CorsOptions;
use super::nest_application_context_options_interface::NestApplicationContextOptions;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NestApplicationOptions {
    pub context: NestApplicationContextOptions,
    pub cors: Option<CorsOptions>,
    pub body_parser: bool,
    pub raw_body: bool,
    pub force_close_connections: bool,
}

impl Default for NestApplicationOptions {
    fn default() -> Self {
        Self {
            context: NestApplicationContextOptions::default(),
            cors: None,
            body_parser: true,
            raw_body: false,
            force_close_connections: false,
        }
    }
}
