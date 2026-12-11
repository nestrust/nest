//! Source: nestjs-upstream/packages/core/router/router-explorer.ts.

use crate::core::metadata::{ControllerMetadata, RouteMetadata};
use crate::core::router::{
    PathsExplorer, RouteDefinition, RouteExecutionContext, RouteInfo, RoutePathFactory,
    RoutePathMetadata, request_method_label, split_path_variants,
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RouterExplorer {
    paths_explorer: PathsExplorer,
    route_path_factory: RoutePathFactory,
}

impl RouterExplorer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn extract_router_path(&self, controller: &ControllerMetadata) -> Vec<String> {
        split_path_variants(&controller.base_path)
    }

    pub fn explore(
        &self,
        controller: &ControllerMetadata,
        routes: impl IntoIterator<Item = RouteMetadata>,
        metadata: &RoutePathMetadata<'_>,
    ) -> Vec<RouteExecutionContext> {
        let routes = routes.into_iter().collect::<Vec<_>>();
        let route_definitions = self
            .paths_explorer
            .scan_for_paths(controller, routes.iter());

        route_definitions
            .into_iter()
            .flat_map(|definition| self.apply_route_definition(definition, metadata))
            .collect()
    }

    fn apply_route_definition(
        &self,
        definition: RouteDefinition,
        metadata: &RoutePathMetadata<'_>,
    ) -> Vec<RouteExecutionContext> {
        definition
            .paths
            .iter()
            .flat_map(|method_path| {
                let mut route_path_metadata = metadata.clone();
                route_path_metadata.method_path = Some(method_path);
                route_path_metadata.method_version = definition.version.as_deref();
                self.route_path_factory
                    .create_from_metadata(&route_path_metadata)
                    .into_iter()
                    .map(|path| {
                        let route =
                            RouteInfo::new(path, request_method_label(definition.request_method))
                                .with_handler(definition.handler_id.clone())
                                .with_method_name(definition.method_name.clone());
                        RouteExecutionContext::new(route, &definition.handler_id)
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    }
}
