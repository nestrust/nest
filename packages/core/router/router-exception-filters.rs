use crate::{
    adapters::AbstractHttpAdapter,
    exceptions::exceptions_handler::ExceptionsHandler,
    router::interfaces::exceptions_filter_interface::{
        ExceptionFilterMetadata, SelectedExceptionFilter,
    },
};
use std::sync::Arc;
pub struct RouterExceptionFilters;
impl RouterExceptionFilters {
    pub fn create(
        &self,
        adapter: Arc<dyn AbstractHttpAdapter>,
        global: &[ExceptionFilterMetadata],
        class: &[ExceptionFilterMetadata],
        method: &[ExceptionFilterMetadata],
    ) -> ExceptionsHandler {
        let filters = global
            .iter()
            .chain(class)
            .chain(method)
            .cloned()
            .map(Into::into)
            .collect::<Vec<SelectedExceptionFilter>>();
        self.createSelected(adapter, &filters, None)
    }
    /// Input order is global -> class -> method. Filter precedence is reversed.
    pub fn createSelected(
        &self,
        adapter: Arc<dyn AbstractHttpAdapter>,
        filters: &[SelectedExceptionFilter],
        logger: Option<crate::errors::exception_handler::LogSink>,
    ) -> ExceptionsHandler {
        let mut handler = ExceptionsHandler::new(adapter);
        if let Some(logger) = logger {
            handler = handler.withLogger(logger);
        }
        handler.setSelectedFilters(filters.iter().rev().cloned().collect());
        handler
    }
    pub fn getGlobalMetadata(
        &self,
        global: &[ExceptionFilterMetadata],
    ) -> Vec<ExceptionFilterMetadata> {
        global.to_vec()
    }
}
