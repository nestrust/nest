//! Source: nestjs-upstream/packages/core/router/router-execution-context.ts.

use crate::core::helpers::{ContextCreator, ExecutionContextHost};
use crate::core::metadata::HandlerId;
use crate::core::router::RouteInfo;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteExecutionContext {
    pub route: RouteInfo,
    pub context: ExecutionContextHost,
}

impl RouteExecutionContext {
    pub fn new(route: RouteInfo, handler: &HandlerId) -> Self {
        Self {
            route,
            context: ContextCreator::create_http(handler, Vec::<String>::new()),
        }
    }
}
