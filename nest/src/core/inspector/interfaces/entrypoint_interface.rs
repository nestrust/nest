//! Source: nestjs-upstream/packages/core/inspector/interfaces/entrypoint.interface.ts.

use std::collections::BTreeMap;

use crate::core::metadata::RequestMethod;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entrypoint {
    pub id: Option<String>,
    pub entrypoint_type: String,
    pub method_name: String,
    pub class_name: String,
    pub class_node_id: String,
    pub metadata: EntrypointMetadata,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntrypointMetadata {
    Http(HttpEntrypointMetadata),
    Middleware(MiddlewareEntrypointMetadata),
    Custom(BTreeMap<String, String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpEntrypointMetadata {
    pub key: String,
    pub path: String,
    pub request_method: RequestMethod,
    pub method_version: Option<String>,
    pub controller_version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MiddlewareEntrypointMetadata {
    pub key: String,
    pub path: String,
    pub request_method: RequestMethod,
    pub version: Option<String>,
}
