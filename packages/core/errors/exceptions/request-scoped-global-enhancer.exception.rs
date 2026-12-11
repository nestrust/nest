use super::runtime_exception::RuntimeException;
use crate::errors::messages::*;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestScopedGlobalEnhancerException(pub RuntimeException);
impl RequestScopedGlobalEnhancerException {
    pub fn new(token: &str, provider: &str, kind: GlobalEnhancerKind) -> Self {
        Self(RuntimeException::new(
            REQUEST_SCOPED_GLOBAL_ENHANCER_MESSAGE(token, provider, kind),
        ))
    }
}
impl std::fmt::Display for RequestScopedGlobalEnhancerException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for RequestScopedGlobalEnhancerException {}
