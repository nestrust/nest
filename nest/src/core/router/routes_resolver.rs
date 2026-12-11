//! Source: nestjs-upstream/packages/core/router/routes-resolver.ts.

use crate::core::application_config::ApplicationConfig;
use crate::core::metadata::{MetadataRegistry, RouteMetadata};
use crate::core::router::{RouteExecutionContext, RouteInfo, RoutePathMetadata, RouterExplorer};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RoutesResolver;

impl RoutesResolver {
    pub fn resolve(&self, routes: impl IntoIterator<Item = RouteMetadata>) -> Vec<RouteInfo> {
        routes
            .into_iter()
            .map(|route| RouteInfo::from_metadata(&route))
            .collect()
    }

    pub fn resolve_registry(
        &self,
        registry: &MetadataRegistry,
        application_config: &ApplicationConfig,
    ) -> Vec<RouteExecutionContext> {
        let explorer = RouterExplorer::new();
        let mut resolved = Vec::new();

        for module in registry.modules() {
            for controller in &module.controllers {
                for controller_path in explorer.extract_router_path(controller) {
                    let metadata = RoutePathMetadata {
                        global_prefix: application_config.global_prefix(),
                        module_path: None,
                        controller_path: Some(&controller_path),
                        method_path: None,
                        controller_version: controller.version.as_deref(),
                        method_version: None,
                    };
                    resolved.extend(explorer.explore(
                        controller,
                        registry.controller_routes(controller).cloned(),
                        &metadata,
                    ));
                }
            }
        }

        resolved
    }
}
