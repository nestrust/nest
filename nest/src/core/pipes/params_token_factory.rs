//! Source: nestjs-upstream/packages/core/pipes/params-token-factory.ts.

use crate::common::enums::RouteParamtypes;
use crate::core::helpers::param_source_label;
use crate::core::metadata::RouteParamMetadata;

pub struct ParamsTokenFactory;

impl ParamsTokenFactory {
    pub fn exchange_enum_for_string(&self, param_type: RouteParamtypes) -> &'static str {
        match param_type {
            RouteParamtypes::Body => "body",
            RouteParamtypes::Param => "param",
            RouteParamtypes::Query => "query",
            _ => "custom",
        }
    }

    pub fn exchange_key_for_value(&self, metadata: &RouteParamMetadata) -> String {
        match &metadata.name {
            Some(name) => format!("{}:{}", param_source_label(metadata.source), name),
            None => param_source_label(metadata.source).to_owned(),
        }
    }
}
