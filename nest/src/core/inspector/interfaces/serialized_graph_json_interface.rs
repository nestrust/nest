//! Source: nestjs-upstream/packages/core/inspector/interfaces/serialized-graph-json.interface.ts.

use std::collections::BTreeMap;

use super::{Edge, Entrypoint, Extras, Node, SerializedGraphMetadata};
use crate::core::inspector::SerializedGraphStatus;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SerializedGraphJson {
    pub nodes: BTreeMap<String, Node>,
    pub edges: BTreeMap<String, Edge>,
    pub entrypoints: BTreeMap<String, Vec<Entrypoint>>,
    pub extras: Extras,
    pub status: Option<SerializedGraphStatus>,
    pub metadata: Option<SerializedGraphMetadata>,
}
