use super::runtime_exception::RuntimeException;
use crate::errors::messages::*;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndefinedModuleException(pub RuntimeException);
impl UndefinedModuleException {
    pub fn new(parent: &str, index: usize, scope: &[&str]) -> Self {
        Self(RuntimeException::new(UNDEFINED_MODULE_MESSAGE(
            parent, index, scope,
        )))
    }
}
impl std::fmt::Display for UndefinedModuleException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for UndefinedModuleException {}
