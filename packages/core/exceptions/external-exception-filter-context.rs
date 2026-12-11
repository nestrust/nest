use super::external_exceptions_handler::{
    ExternalExceptionsHandler, ExternalFilterMetadata, SelectedExternalFilter,
};
pub struct ExternalExceptionFilterContext;
impl ExternalExceptionFilterContext {
    pub fn create(
        &self,
        global: &[ExternalFilterMetadata],
        class: &[ExternalFilterMetadata],
        method: &[ExternalFilterMetadata],
    ) -> ExternalExceptionsHandler {
        let filters = global
            .iter()
            .chain(class)
            .chain(method)
            .cloned()
            .map(Into::into)
            .collect::<Vec<SelectedExternalFilter>>();
        self.createSelected(&filters, None)
    }
    pub fn createSelected(
        &self,
        filters: &[SelectedExternalFilter],
        logger: Option<crate::errors::exception_handler::LogSink>,
    ) -> ExternalExceptionsHandler {
        let mut handler = ExternalExceptionsHandler::default();
        if let Some(logger) = logger {
            handler = handler.withLogger(logger);
        }
        handler.setSelectedFilters(filters.iter().rev().cloned().collect());
        handler
    }
    pub fn getGlobalMetadata(
        &self,
        global: &[ExternalFilterMetadata],
    ) -> Vec<ExternalFilterMetadata> {
        global.to_vec()
    }
}
