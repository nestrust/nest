use super::runtime_exception::RuntimeException;
use crate::errors::messages::*;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidMiddlewareConfigurationException(pub RuntimeException);
impl InvalidMiddlewareConfigurationException {
    pub fn new(reason: Option<&str>) -> Self {
        Self(RuntimeException::new(
            reason.filter(|s| !s.is_empty()).map_or_else(
                || INVALID_MIDDLEWARE_CONFIGURATION.to_owned(),
                |s| format!("{INVALID_MIDDLEWARE_CONFIGURATION} {s}"),
            ),
        ))
    }
}
impl std::fmt::Display for InvalidMiddlewareConfigurationException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for InvalidMiddlewareConfigurationException {}
