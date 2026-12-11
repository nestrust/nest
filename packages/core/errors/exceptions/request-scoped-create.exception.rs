use super::runtime_exception::RuntimeException;
use crate::errors::messages::*;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestScopedCreateException(pub RuntimeException);
impl RequestScopedCreateException {
    pub fn new(name: &str) -> Self {
        Self(RuntimeException::new(REQUEST_SCOPED_CREATE_MESSAGE(name)))
    }
}
impl std::fmt::Display for RequestScopedCreateException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for RequestScopedCreateException {}
