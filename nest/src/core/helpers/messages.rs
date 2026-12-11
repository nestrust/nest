//! Source: nestjs-upstream/packages/core/helpers/messages.ts.

use crate::common::enums::RequestMethod as CommonRequestMethod;
use crate::common::interfaces::VersionValue;
use crate::core::metadata::RouteParamSource;

pub fn module_init_message(module: &str) -> String {
    format!("{module} dependencies initialized")
}

pub fn route_mapped_message(path: &str, method: CommonRequestMethod) -> String {
    format!("Mapped {{{path}, {}}} route", method.as_str())
}

pub fn versioned_route_mapped_message(
    path: &str,
    method: CommonRequestMethod,
    version: &VersionValue,
) -> String {
    format!(
        "Mapped {{{path}, {}}} (version: {}) route",
        method.as_str(),
        format_version_value(version)
    )
}

pub fn controller_mapping_message(name: &str, path: &str) -> String {
    format!("{name} {{{path}}}:")
}

pub fn versioned_controller_mapping_message(
    name: &str,
    path: &str,
    version: &VersionValue,
) -> String {
    format!(
        "{name} {{{path}}} (version: {}):",
        format_version_value(version)
    )
}

pub fn invalid_execution_context(method_name: &str, current_context: &str) -> String {
    format!(
        "Calling {method_name} is not allowed in this context. Your current execution context is \"{current_context}\"."
    )
}

pub fn param_source_label(source: RouteParamSource) -> &'static str {
    match source {
        RouteParamSource::Body => "body",
        RouteParamSource::Param => "param",
        RouteParamSource::Query => "query",
        RouteParamSource::Header => "header",
        RouteParamSource::Request => "request",
        RouteParamSource::Response => "response",
    }
}

fn format_version_value(version: &VersionValue) -> String {
    match version {
        VersionValue::Neutral => "Neutral".to_owned(),
        VersionValue::Single(version) => version.clone(),
        VersionValue::Many(versions) => versions
            .iter()
            .map(format_version_value)
            .collect::<Vec<_>>()
            .join(","),
    }
}
