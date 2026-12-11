use super::runtime_exception::RuntimeException;
use crate::errors::messages::*;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidModuleException(pub RuntimeException);
impl InvalidModuleException {
    pub fn new(parent: &str, index: usize, scope: &[&str], value: &str, value_type: &str) -> Self {
        Self(RuntimeException::new(INVALID_MODULE_MESSAGE(
            parent, index, scope, value, value_type,
        )))
    }
}
impl std::fmt::Display for InvalidModuleException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for InvalidModuleException {}
