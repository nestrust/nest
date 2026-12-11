//! Source: nestjs-upstream/packages/core/constants.ts.

use crate::common::constants::EnhancerSubtype;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoreMessages {
    pub application_start: &'static str,
    pub application_ready: &'static str,
    pub microservice_ready: &'static str,
    pub unknown_exception_message: &'static str,
    pub error_during_shutdown: &'static str,
    pub call_listen_first: &'static str,
}

pub const MESSAGES: CoreMessages = CoreMessages {
    application_start: "Starting Nest application...",
    application_ready: "Nest application successfully started",
    microservice_ready: "Nest microservice successfully started",
    unknown_exception_message: "Internal server error",
    error_during_shutdown: "Error happened during shutdown",
    call_listen_first: "app.listen() needs to be called before calling app.getUrl()",
};

pub const APP_INTERCEPTOR: &str = "APP_INTERCEPTOR";
pub const APP_PIPE: &str = "APP_PIPE";
pub const APP_GUARD: &str = "APP_GUARD";
pub const APP_FILTER: &str = "APP_FILTER";

pub const ENHANCER_TOKEN_TO_SUBTYPE_MAP: [(&str, EnhancerSubtype); 4] = [
    (APP_GUARD, EnhancerSubtype::Guard),
    (APP_INTERCEPTOR, EnhancerSubtype::Interceptor),
    (APP_PIPE, EnhancerSubtype::Pipe),
    (APP_FILTER, EnhancerSubtype::Filter),
];

pub fn enhancer_subtype_for_token(token: &str) -> Option<EnhancerSubtype> {
    ENHANCER_TOKEN_TO_SUBTYPE_MAP
        .iter()
        .find_map(|(enhancer_token, subtype)| (*enhancer_token == token).then_some(*subtype))
}
