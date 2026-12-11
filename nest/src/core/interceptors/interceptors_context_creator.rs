//! Source: nestjs-upstream/packages/core/interceptors/interceptors-context-creator.ts.

use crate::core::metadata::{ControllerMetadata, RouteMetadata};

pub struct InterceptorsContextCreator;

impl InterceptorsContextCreator {
    pub fn create(
        &self,
        controller: Option<&ControllerMetadata>,
        _route: Option<&RouteMetadata>,
    ) -> Vec<crate::core::metadata::InjectionToken> {
        controller
            .map(|controller| controller.enhancers.interceptors.clone())
            .unwrap_or_default()
    }
}
