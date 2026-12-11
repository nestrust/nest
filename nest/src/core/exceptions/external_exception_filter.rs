//! Source: nestjs-upstream/packages/core/exceptions/external-exception-filter.ts.

use crate::core::exceptions::{ArgumentsHost, ExceptionObject};

pub struct ExternalExceptionFilter {
    pub log_errors: bool,
}

impl Default for ExternalExceptionFilter {
    fn default() -> Self {
        Self { log_errors: true }
    }
}

impl ExternalExceptionFilter {
    pub fn catch(
        &self,
        exception: ExceptionObject,
        _host: &ArgumentsHost,
    ) -> Result<String, ExceptionObject> {
        Err(exception)
    }
}
