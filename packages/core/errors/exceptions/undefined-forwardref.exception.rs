use super::runtime_exception::RuntimeException;
use crate::errors::messages::*;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndefinedForwardRefException(pub RuntimeException);
impl UndefinedForwardRefException {
    pub fn new(scope: &[&str]) -> Self {
        Self(RuntimeException::new(UNDEFINED_FORWARDREF_MESSAGE(scope)))
    }
}
impl std::fmt::Display for UndefinedForwardRefException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for UndefinedForwardRefException {}
