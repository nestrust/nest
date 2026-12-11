//! Source: nestjs-upstream/packages/websockets/exceptions/ws-exceptions-handler.ts.

use std::fmt;

use crate::websockets::errors::{WsException, WsExceptionError};
use crate::websockets::exceptions::{BaseWsExceptionFilter, ErrorPayload, WsExceptionFilter};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WsArgumentsHost {
    client_can_emit: bool,
    pattern: String,
    data: Option<String>,
}

impl WsArgumentsHost {
    pub fn new(pattern: impl Into<String>, data: Option<impl Into<String>>) -> Self {
        Self {
            client_can_emit: true,
            pattern: pattern.into(),
            data: data.map(Into::into),
        }
    }

    pub fn without_emit(pattern: impl Into<String>, data: Option<impl Into<String>>) -> Self {
        Self {
            client_can_emit: false,
            pattern: pattern.into(),
            data: data.map(Into::into),
        }
    }

    pub fn client_can_emit(&self) -> bool {
        self.client_can_emit
    }

    pub fn pattern(&self) -> &str {
        &self.pattern
    }

    pub fn data(&self) -> Option<&str> {
        self.data.as_deref()
    }
}

type WsExceptionFilterFn<E> = dyn Fn(&E, &WsArgumentsHost);

pub struct ExceptionFilterMetadata<E = WsException> {
    predicate: Box<dyn Fn(&E) -> bool>,
    func: Box<WsExceptionFilterFn<E>>,
}

impl<E> fmt::Debug for ExceptionFilterMetadata<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ExceptionFilterMetadata")
            .finish_non_exhaustive()
    }
}

impl<E> ExceptionFilterMetadata<E> {
    pub fn new(
        predicate: impl Fn(&E) -> bool + 'static,
        func: impl Fn(&E, &WsArgumentsHost) + 'static,
    ) -> Self {
        Self {
            predicate: Box::new(predicate),
            func: Box::new(func),
        }
    }

    pub fn matches(&self, exception: &E) -> bool {
        (self.predicate)(exception)
    }

    pub fn invoke(&self, exception: &E, host: &WsArgumentsHost) {
        (self.func)(exception, host);
    }
}

#[derive(Debug)]
pub struct WsExceptionsHandler {
    base_filter: BaseWsExceptionFilter,
    filters: Vec<ExceptionFilterMetadata>,
}

impl Default for WsExceptionsHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl WsExceptionsHandler {
    pub fn new() -> Self {
        Self {
            base_filter: BaseWsExceptionFilter::new(),
            filters: Vec::new(),
        }
    }

    pub fn without_cause() -> Self {
        Self {
            base_filter: BaseWsExceptionFilter::without_cause(),
            filters: Vec::new(),
        }
    }

    pub fn set_custom_filters(&mut self, filters: Vec<ExceptionFilterMetadata>) {
        self.filters = filters;
    }

    pub fn invoke_custom_filters(&self, exception: &WsException, host: &WsArgumentsHost) -> bool {
        let Some(filter) = self.filters.iter().find(|filter| filter.matches(exception)) else {
            return false;
        };

        filter.invoke(exception, host);
        true
    }

    pub fn handle(&self, exception: WsException, host: &WsArgumentsHost) -> Option<ErrorPayload> {
        if self.invoke_custom_filters(&exception, host) || !host.client_can_emit() {
            return None;
        }

        if let WsExceptionError::Object(entries) = exception.get_error() {
            if !entries.contains_key("message") {
                return Some(ErrorPayload {
                    status: "error",
                    message: serde_json::to_string(entries)
                        .unwrap_or_else(|_| exception.message().to_owned()),
                    cause: None,
                });
            }
        }

        Some(
            self.base_filter
                .catch(exception, host.pattern(), host.data()),
        )
    }
}
