//! Source: nestjs-upstream/packages/common/utils/assign-custom-metadata.util.ts.

use crate::common::constants::CUSTOM_ROUTE_ARGS_METADATA;
use crate::common::decorators::{ParamData, RouteParamDecoratorMetadata};
use crate::core::metadata::InjectionToken;
use std::collections::BTreeMap;
use std::fmt;

pub fn assign_custom_parameter_metadata(
    args: &BTreeMap<String, RouteParamDecoratorMetadata>,
    paramtype: impl fmt::Display,
    index: usize,
    factory: impl Into<String>,
    data: Option<ParamData>,
    pipes: Vec<InjectionToken>,
) -> BTreeMap<String, RouteParamDecoratorMetadata> {
    let mut next_args = args.clone();
    let metadata = RouteParamDecoratorMetadata {
        index,
        paramtype: None,
        data,
        pipes,
        custom_factory: Some(factory.into()),
    };
    next_args.insert(
        format!("{paramtype}{CUSTOM_ROUTE_ARGS_METADATA}:{index}"),
        metadata,
    );
    next_args
}
