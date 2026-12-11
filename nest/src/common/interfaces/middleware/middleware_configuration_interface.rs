//! Port path for upstream `packages/common/interfaces/middleware/middleware-configuration.interface`.

use crate::common::enums::RequestMethod;
use crate::core::metadata::InjectionToken;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MiddlewareRoute {
    pub path: String,
    pub method: Option<RequestMethod>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MiddlewareConfiguration {
    pub middleware: Vec<String>,
    pub for_routes: Vec<MiddlewareRoute>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MiddlewareInput {
    Function(String),
    Class(InjectionToken),
}
