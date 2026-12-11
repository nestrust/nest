pub use nest_common::constants::EnhancerSubtype;
pub struct Messages;
impl Messages {
    pub const APPLICATION_START: &str = "Starting Nest application...";
    pub const APPLICATION_READY: &str = "Nest application successfully started";
    pub const MICROSERVICE_READY: &str = "Nest microservice successfully started";
    pub const UNKNOWN_EXCEPTION_MESSAGE: &str = "Internal server error";
    pub const ERROR_DURING_SHUTDOWN: &str = "Error happened during shutdown";
    pub const CALL_LISTEN_FIRST: &str =
        "app.listen() needs to be called before calling app.getUrl()";
}
pub const MESSAGES: Messages = Messages;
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
