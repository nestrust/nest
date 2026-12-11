//! WebSocket exception filters and handler metadata.

pub mod base_ws_exception_filter;
pub mod ws_exceptions_handler;

pub use crate::websockets::errors::{WsException, WsExceptionError};
pub use base_ws_exception_filter::{
    BaseWsExceptionFilter, ErrorCause, ErrorPayload, WsExceptionFilter,
};
pub use ws_exceptions_handler::{ExceptionFilterMetadata, WsArgumentsHost, WsExceptionsHandler};
