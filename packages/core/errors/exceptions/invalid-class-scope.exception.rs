use super::runtime_exception::RuntimeException;
use crate::errors::messages::*;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidClassScopeException(pub RuntimeException);
impl InvalidClassScopeException {
    pub fn new(name: Option<&str>) -> Self {
        Self(RuntimeException::new(INVALID_CLASS_SCOPE_MESSAGE(name)))
    }
}
impl std::fmt::Display for InvalidClassScopeException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for InvalidClassScopeException {}
