use super::runtime_exception::RuntimeException;
use crate::errors::messages::*;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndefinedModuleEntryException(pub RuntimeException);
impl UndefinedModuleEntryException {
    pub fn new(parent: &str, key: ModuleMetadataKey, index: usize) -> Self {
        Self(RuntimeException::new(UNDEFINED_MODULE_ENTRY_MESSAGE(
            parent, key, index,
        )))
    }
}
impl std::fmt::Display for UndefinedModuleEntryException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for UndefinedModuleEntryException {}
