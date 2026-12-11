use super::runtime_exception::RuntimeException;
use crate::errors::messages::*;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidProviderException(pub RuntimeException);
impl InvalidProviderException {
    pub fn new(token: &crate::injector::instance_wrapper::InjectionToken, module: &str) -> Self {
        Self(RuntimeException::new(INVALID_PROVIDER_MESSAGE(
            token, module,
        )))
    }
}
impl std::fmt::Display for InvalidProviderException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for InvalidProviderException {}
