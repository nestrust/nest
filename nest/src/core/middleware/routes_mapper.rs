//! Source: nestjs-upstream/packages/core/middleware/routes-mapper.ts.

use crate::core::application_config::ApplicationConfig;
use crate::core::metadata::{ControllerMetadata, MetadataRegistry};
use crate::core::middleware::VersionValue;
use crate::core::router::{
    RouteInfo, add_leading_slash, append_path, request_method_label, split_path_variants,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MiddlewareRouteInput {
    Path(String),
    Route(RouteInfo),
    Controller(ControllerMetadata),
}

impl From<&str> for MiddlewareRouteInput {
    fn from(value: &str) -> Self {
        Self::Path(value.to_owned())
    }
}

impl From<String> for MiddlewareRouteInput {
    fn from(value: String) -> Self {
        Self::Path(value)
    }
}

impl From<RouteInfo> for MiddlewareRouteInput {
    fn from(value: RouteInfo) -> Self {
        Self::Route(value)
    }
}

impl From<ControllerMetadata> for MiddlewareRouteInput {
    fn from(value: ControllerMetadata) -> Self {
        Self::Controller(value)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RoutesMapper<'a> {
    registry: Option<&'a MetadataRegistry>,
    application_config: Option<&'a ApplicationConfig>,
}

impl<'a> RoutesMapper<'a> {
    pub fn new(
        registry: Option<&'a MetadataRegistry>,
        application_config: Option<&'a ApplicationConfig>,
    ) -> Self {
        Self {
            registry,
            application_config,
        }
    }

    /// Port of `packages/core/middleware/routes-mapper.ts#mapRouteToRouteInfo`.
    pub fn map_route_to_route_info(
        &self,
        controller_or_route: MiddlewareRouteInput,
    ) -> Vec<RouteInfo> {
        match controller_or_route {
            MiddlewareRouteInput::Path(route_path) => self.get_route_info_from_path(&route_path),
            MiddlewareRouteInput::Route(route_info) => self.get_route_info_from_object(route_info),
            MiddlewareRouteInput::Controller(controller) => {
                self.get_route_info_from_controller(&controller)
            }
        }
    }

    fn get_route_info_from_path(&self, route_path: &str) -> Vec<RouteInfo> {
        vec![RouteInfo::new(add_leading_slash(route_path), "ALL")]
    }

    fn get_route_info_from_object(&self, route_info_object: RouteInfo) -> Vec<RouteInfo> {
        vec![RouteInfo {
            path: add_leading_slash(&route_info_object.path),
            method: route_info_object.method,
            handler_id: route_info_object.handler_id,
            method_name: route_info_object.method_name,
            version: route_info_object.version,
        }]
    }

    fn get_route_info_from_controller(&self, controller: &ControllerMetadata) -> Vec<RouteInfo> {
        let Some(registry) = self.registry else {
            return Vec::new();
        };
        let global_prefix = self
            .application_config
            .and_then(ApplicationConfig::global_prefix)
            .unwrap_or_default();
        let normalized_global_path = normalize_global_path(global_prefix);

        registry
            .controller_routes(controller)
            .flat_map(|route| {
                let normalized_global_path = normalized_global_path.clone();
                split_path_variants(&controller.base_path)
                    .into_iter()
                    .flat_map(move |controller_path| {
                        let normalized_global_path = normalized_global_path.clone();
                        split_path_variants(&route.path)
                            .into_iter()
                            .map(move |method_path| {
                                let endpoint_path = append_path(&controller_path, &method_path);
                                let endpoint_path =
                                    append_path(&normalized_global_path, &endpoint_path);
                                let mut route_info = RouteInfo::new(
                                    endpoint_path,
                                    request_method_label(route.method),
                                )
                                .with_handler(route.handler_id.clone())
                                .with_method_name(route.handler_id.method_name());
                                route_info.version = route
                                    .version
                                    .clone()
                                    .or(controller.version.clone())
                                    .map(VersionValue::Single);
                                route_info
                            })
                    })
            })
            .collect()
    }
}

fn normalize_global_path(path: &str) -> String {
    let prefix = add_leading_slash(path);
    if prefix == "/" { String::new() } else { prefix }
}
