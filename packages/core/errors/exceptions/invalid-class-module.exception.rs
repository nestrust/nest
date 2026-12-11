use super::runtime_exception::RuntimeException;
use crate::errors::messages::*;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidClassModuleException(pub RuntimeException);
impl InvalidClassModuleException {
    pub fn new(name: &str, scope: &[&str], kind: InvalidClassKind) -> Self {
        Self(RuntimeException::new(
            USING_INVALID_CLASS_AS_A_MODULE_MESSAGE(name, scope, kind),
        ))
    }
}
impl std::fmt::Display for InvalidClassModuleException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for InvalidClassModuleException {}
