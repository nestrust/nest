use super::base_exception_filter::{BaseExceptionFilter, HttpError};
use crate::{
    adapters::{AbstractHttpAdapter, HttpRequest, ResponseRef},
    router::interfaces::exceptions_filter_interface::{
        ExceptionFilterMetadata, SelectedExceptionFilter,
    },
};
use std::sync::Arc;
pub struct ExceptionsHandler {
    base: BaseExceptionFilter,
    filters: Vec<SelectedExceptionFilter>,
}
impl ExceptionsHandler {
    pub fn new(adapter: Arc<dyn AbstractHttpAdapter>) -> Self {
        Self {
            base: BaseExceptionFilter::new(adapter),
            filters: vec![],
        }
    }
    pub fn withLogger(mut self, logger: crate::errors::exception_handler::LogSink) -> Self {
        self.base = self.base.withLogger(logger);
        self
    }
    pub async fn next(
        &self,
        error: HttpError,
        req: Arc<HttpRequest>,
        response: ResponseRef,
    ) -> Result<(), String> {
        if self
            .invokeCustomFilters(error.clone(), req, response.clone())
            .await?
        {
            return Ok(());
        }
        self.base.catch(&error, &response)
    }
    pub fn setCustomFilters(&mut self, filters: Vec<ExceptionFilterMetadata>) {
        self.setSelectedFilters(filters.into_iter().map(Into::into).collect());
    }
    pub fn setSelectedFilters(&mut self, filters: Vec<SelectedExceptionFilter>) {
        self.filters = filters;
    }
    pub async fn invokeCustomFilters(
        &self,
        error: HttpError,
        req: Arc<HttpRequest>,
        response: ResponseRef,
    ) -> Result<bool, String> {
        if let Some(f) = self.filters.iter().find(|f| f.selector.matches(&error)) {
            let errorForFallback = error.clone();
            let handled = match crate::helpers::rethrow::invoke_callback(|| {
                (f.func)(error, req, response.clone())
            })
            .await
            {
                Ok(Ok(handled)) => handled,
                Ok(Err(failure)) | Err(failure) => {
                    self.base
                        .handleUnknownError(&HttpError::Unknown(failure), &response)?;
                    return Ok(true);
                }
            };
            if self.isLeftUnanswered(handled, &response) {
                self.answerLeftException(&errorForFallback, &response)?;
            }
            Ok(true)
        } else {
            Ok(false)
        }
    }
    fn isLeftUnanswered(&self, _handled: bool, response: &ResponseRef) -> bool {
        // A callback reporting success without committing a response must not
        // strand a native request. Only the adapter can attest commitment.
        !self.base.applicationRef.isHeadersSent(response)
    }
    fn answerLeftException(&self, error: &HttpError, response: &ResponseRef) -> Result<(), String> {
        match self.base.catch(error, response) {
            Ok(()) => Ok(()),
            Err(failure) => self
                .base
                .handleUnknownError(&HttpError::Unknown(failure), response),
        }
    }
}
