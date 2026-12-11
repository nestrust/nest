//! Source: nestjs-upstream/packages/common/pipes/file/parse-file-options.interface.ts.

use super::FileValidator;
use std::fmt;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseFilePipeError {
    pub status_code: u16,
    pub message: String,
}

impl fmt::Display for ParseFilePipeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.status_code, self.message)
    }
}

impl std::error::Error for ParseFilePipeError {}

pub type ParseFileExceptionFactory = Arc<dyn Fn(String) -> ParseFilePipeError + Send + Sync>;

#[derive(Clone)]
pub struct ParseFileOptions {
    pub validators: Vec<Arc<dyn FileValidator>>,
    pub error_http_status_code: u16,
    pub exception_factory: Option<ParseFileExceptionFactory>,
    pub file_is_required: Option<bool>,
}

impl Default for ParseFileOptions {
    fn default() -> Self {
        Self {
            validators: Vec::new(),
            error_http_status_code: 400,
            exception_factory: None,
            file_is_required: None,
        }
    }
}

impl ParseFileOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_validator(mut self, validator: impl FileValidator + 'static) -> Self {
        self.validators.push(Arc::new(validator));
        self
    }

    pub fn with_error_http_status_code(mut self, status_code: u16) -> Self {
        self.error_http_status_code = status_code;
        self
    }

    pub fn with_exception_factory(
        mut self,
        exception_factory: impl Fn(String) -> ParseFilePipeError + Send + Sync + 'static,
    ) -> Self {
        self.exception_factory = Some(Arc::new(exception_factory));
        self
    }

    pub fn file_is_required(mut self, file_is_required: bool) -> Self {
        self.file_is_required = Some(file_is_required);
        self
    }
}
