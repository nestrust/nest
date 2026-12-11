use super::runtime_exception::RuntimeException;
use crate::errors::messages::*;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownRequestMappingException(pub RuntimeException);
impl UnknownRequestMappingException {
    pub fn new(name: Option<&str>) -> Self {
        Self(RuntimeException::new(UNKNOWN_REQUEST_MAPPING(name)))
    }
}
impl std::fmt::Display for UnknownRequestMappingException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for UnknownRequestMappingException {}
