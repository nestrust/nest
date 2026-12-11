//! Source: nestjs-upstream/packages/core/router/paths-explorer.ts.

use crate::core::metadata::{ControllerMetadata, HandlerId, RequestMethod, RouteMetadata};
use crate::core::router::split_path_variants;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PathsExplorer;

impl PathsExplorer {
    pub fn scan_for_paths<'a>(
        &self,
        controller: &'a ControllerMetadata,
        routes: impl IntoIterator<Item = &'a RouteMetadata>,
    ) -> Vec<RouteDefinition> {
        routes
            .into_iter()
            .filter(|route| route.handler_id.belongs_to(&controller.token))
            .map(RouteDefinition::from_metadata)
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteDefinition {
    pub paths: Vec<String>,
    pub request_method: RequestMethod,
    pub handler_id: HandlerId,
    pub method_name: String,
    pub version: Option<String>,
}

impl RouteDefinition {
    pub fn from_metadata(route: &RouteMetadata) -> Self {
        Self {
            paths: split_path_variants(&route.path),
            request_method: route.method,
            handler_id: route.handler_id.clone(),
            method_name: route.handler_id.method_name().to_owned(),
            version: route.version.clone(),
        }
    }
}
