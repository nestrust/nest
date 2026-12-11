use super::runtime_exception::RuntimeException;
use crate::errors::messages::*;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteConflictException(pub RuntimeException);
impl RouteConflictException {
    pub fn new(messages: &[String]) -> Self {
        Self(RuntimeException::new(ROUTE_CONFLICT_MESSAGE(messages)))
    }
}
impl std::fmt::Display for RouteConflictException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for RouteConflictException {}
