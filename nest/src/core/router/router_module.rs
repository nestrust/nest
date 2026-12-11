//! Source: nestjs-upstream/packages/core/router/router-module.ts.

use crate::core::router::RouteInfo;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RouterModule {
    routes: Vec<RouteInfo>,
}

impl RouterModule {
    pub fn register(&mut self, route: RouteInfo) {
        self.routes.push(route);
    }

    pub fn routes(&self) -> &[RouteInfo] {
        &self.routes
    }
}
