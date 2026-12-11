use super::runtime_exception::RuntimeException;
use crate::errors::messages::*;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UninstantiatedGlobalEnhancerException(pub RuntimeException);
impl UninstantiatedGlobalEnhancerException {
    pub fn new(token: &str, provider: &str) -> Self {
        Self(RuntimeException::new(
            UNINSTANTIATED_GLOBAL_ENHANCER_MESSAGE(token, provider),
        ))
    }
}
impl std::fmt::Display for UninstantiatedGlobalEnhancerException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for UninstantiatedGlobalEnhancerException {}
