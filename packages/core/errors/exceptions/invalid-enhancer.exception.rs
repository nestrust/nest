use super::runtime_exception::RuntimeException;
use crate::errors::messages::*;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidEnhancerException(pub RuntimeException);
impl InvalidEnhancerException {
    pub fn new(kind: &str, method: &str, description: &str) -> Self {
        Self(RuntimeException::new(INVALID_ENHANCER_MESSAGE(
            kind,
            method,
            description,
        )))
    }
}
impl std::fmt::Display for InvalidEnhancerException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for InvalidEnhancerException {}
