//! Source: nestjs-upstream/packages/core/helpers/external-context-creator.ts.

use crate::core::helpers::{ExecutionContextHost, RouteParamValue};
use crate::core::metadata::RouteParamMetadata;

pub struct ExternalContextCreator;

impl ExternalContextCreator {
    pub fn attach_route_params(
        mut context: ExecutionContextHost,
        params: impl IntoIterator<Item = (RouteParamMetadata, impl Into<String>)>,
    ) -> ExecutionContextHost {
        for (metadata, value) in params {
            context.add_route_param(RouteParamValue::new(metadata, value));
        }
        context
    }
}
