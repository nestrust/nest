//! Source: nestjs-upstream/packages/websockets/context/exception-filters-context.ts.

use crate::websockets::exceptions::{ExceptionFilterMetadata, WsExceptionsHandler};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExceptionFiltersContext;

impl ExceptionFiltersContext {
    pub fn new() -> Self {
        Self
    }

    pub fn create(&self, filters: Vec<ExceptionFilterMetadata>) -> WsExceptionsHandler {
        let mut handler = WsExceptionsHandler::new();
        if !filters.is_empty() {
            handler.set_custom_filters(filters);
        }
        handler
    }
}
