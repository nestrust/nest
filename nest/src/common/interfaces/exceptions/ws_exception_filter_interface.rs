//! Port path for upstream `packages/common/interfaces/exceptions/ws-exception-filter.interface`.

use super::ExceptionFilter;
use crate::core::metadata::InjectionToken;
use serde_json::Value as JsonValue;

pub trait WsExceptionFilter<T = JsonValue>: ExceptionFilter<T> {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WsExceptionFilterMetadata {
    pub func: String,
    pub exception_metatypes: Vec<InjectionToken>,
}
