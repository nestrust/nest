use crate::{exceptions::base_exception_filter::HttpError, injector::instance_wrapper::Instance};
#[derive(Default)]
pub struct ExternalExceptionFilter;
impl ExternalExceptionFilter {
    pub fn catch(&self, exception: HttpError) -> Result<Instance, HttpError> {
        self.catchWithLogger(exception, None)
    }
    pub fn catchWithLogger(
        &self,
        exception: HttpError,
        logger: Option<&crate::errors::exception_handler::LogSink>,
    ) -> Result<Instance, HttpError> {
        exception.logUnhandled(logger);
        Err(exception)
    }
}
