//! Source: nestjs-upstream/packages/core/middleware/middleware-module.ts.

use crate::core::router::RouteInfo;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MiddlewareModule;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MiddlewareRequest {
    pub route: RouteInfo,
}

pub trait NestMiddleware {
    fn use_middleware(&self, request: &MiddlewareRequest, next: &mut dyn FnMut());
}
