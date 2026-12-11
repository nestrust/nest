use super::runtime_exception::RuntimeException;
use crate::errors::messages::*;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidClassException(pub RuntimeException);
impl InvalidClassException {
    pub fn new(value: &str) -> Self {
        Self(RuntimeException::new(INVALID_CLASS_MESSAGE(value)))
    }
}
impl std::fmt::Display for InvalidClassException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for InvalidClassException {}
