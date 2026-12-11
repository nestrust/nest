//! Source: nestjs-upstream/packages/core/middleware/resolver.ts.

use crate::core::middleware::MiddlewareDefinition;
use crate::core::router::RouteInfo;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MiddlewareResolver;

impl MiddlewareResolver {
    pub fn resolve(&self, definitions: &[MiddlewareDefinition], route: &RouteInfo) -> Vec<String> {
        definitions
            .iter()
            .filter(|definition| {
                definition.routes.iter().any(|candidate| {
                    (candidate.path == route.path || candidate.path == "*")
                        && (candidate.method == route.method || candidate.method == "ALL")
                })
            })
            .map(|definition| definition.name.clone())
            .collect()
    }
}
