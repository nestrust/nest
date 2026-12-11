use super::runtime_exception::RuntimeException;
use crate::errors::messages::*;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidExceptionFilterException(pub RuntimeException);
impl InvalidExceptionFilterException {
    pub fn new() -> Self {
        Self(RuntimeException::new(INVALID_EXCEPTION_FILTER))
    }
}
impl std::fmt::Display for InvalidExceptionFilterException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for InvalidExceptionFilterException {}
impl Default for InvalidExceptionFilterException {
    fn default() -> Self {
        Self::new()
    }
}
