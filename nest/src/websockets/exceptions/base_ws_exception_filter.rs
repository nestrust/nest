//! Source: nestjs-upstream/packages/websockets/exceptions/base-ws-exception-filter.ts.

use crate::websockets::errors::WsException;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorPayload {
    pub status: &'static str,
    pub message: String,
    pub cause: Option<ErrorCause>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorCause {
    pub pattern: String,
    pub data: Option<String>,
}

impl ErrorCause {
    pub fn new(pattern: impl Into<String>, data: Option<impl Into<String>>) -> Self {
        Self {
            pattern: pattern.into(),
            data: data.map(Into::into),
        }
    }
}

pub trait WsExceptionFilter<E = WsException> {
    fn catch(&self, exception: E, pattern: &str, data: Option<&str>) -> ErrorPayload;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaseWsExceptionFilter {
    pub include_cause: bool,
}

impl Default for BaseWsExceptionFilter {
    fn default() -> Self {
        Self {
            include_cause: true,
        }
    }
}

impl BaseWsExceptionFilter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn without_cause() -> Self {
        Self {
            include_cause: false,
        }
    }
}

impl WsExceptionFilter for BaseWsExceptionFilter {
    fn catch(&self, exception: WsException, pattern: &str, data: Option<&str>) -> ErrorPayload {
        ErrorPayload {
            status: "error",
            message: exception.message().to_owned(),
            cause: self
                .include_cause
                .then(|| ErrorCause::new(pattern, data.map(str::to_owned))),
        }
    }
}
