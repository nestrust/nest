use super::runtime_exception::RuntimeException;
use crate::errors::messages::*;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidMiddlewareException(pub RuntimeException);
impl InvalidMiddlewareException {
    pub fn new(name: &str) -> Self {
        Self(RuntimeException::new(INVALID_MIDDLEWARE_MESSAGE(name)))
    }
}
impl std::fmt::Display for InvalidMiddlewareException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for InvalidMiddlewareException {}
