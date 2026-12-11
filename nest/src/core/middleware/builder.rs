//! Source: nestjs-upstream/packages/core/middleware/builder.ts.

use crate::core::router::RouteInfo;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MiddlewareBuilder;

impl MiddlewareBuilder {
    pub fn apply(&self, name: impl Into<String>) -> MiddlewareRouteBuilder {
        MiddlewareRouteBuilder {
            name: name.into(),
            routes: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MiddlewareRouteBuilder {
    name: String,
    routes: Vec<RouteInfo>,
}

impl MiddlewareRouteBuilder {
    pub fn for_routes(
        mut self,
        routes: impl IntoIterator<Item = RouteInfo>,
    ) -> MiddlewareDefinition {
        self.routes.extend(routes);
        MiddlewareDefinition {
            name: self.name,
            routes: self.routes,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MiddlewareDefinition {
    pub name: String,
    pub routes: Vec<RouteInfo>,
}
