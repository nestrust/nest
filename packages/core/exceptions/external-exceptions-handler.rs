use super::{base_exception_filter::HttpError, external_exception_filter::ExternalExceptionFilter};
use crate::{
    helpers::execution_context_host::ExecutionContextHost, injector::instance_wrapper::Instance,
};
pub use nest_common::contracts::external_filter::*;
#[derive(Default)]
pub struct ExternalExceptionsHandler {
    filters: Vec<SelectedExternalFilter>,
    base: ExternalExceptionFilter,
    logger: Option<crate::errors::exception_handler::LogSink>,
}
impl ExternalExceptionsHandler {
    pub fn setCustomFilters(&mut self, filters: Vec<ExternalFilterMetadata>) {
        self.setSelectedFilters(filters.into_iter().map(Into::into).collect());
    }
    pub fn setSelectedFilters(&mut self, filters: Vec<SelectedExternalFilter>) {
        self.filters = filters;
    }
    pub fn withLogger(mut self, logger: crate::errors::exception_handler::LogSink) -> Self {
        self.logger = Some(logger);
        self
    }
    pub async fn invokeCustomFilters(
        &self,
        error: HttpError,
        host: ExecutionContextHost,
    ) -> Result<Option<Instance>, HttpError> {
        if let Some(filter) = self.filters.iter().find(|f| f.selector.matches(&error)) {
            crate::helpers::rethrow::invoke_callback(|| (filter.func)(error, host))
                .await
                .map_err(HttpError::Unknown)?
        } else {
            Ok(None)
        }
    }
    pub async fn next(
        &self,
        error: HttpError,
        host: ExecutionContextHost,
    ) -> Result<Instance, HttpError> {
        match self.invokeCustomFilters(error.clone(), host).await? {
            Some(v) => Ok(v),
            None => self.base.catchWithLogger(error, self.logger.as_ref()),
        }
    }
}
