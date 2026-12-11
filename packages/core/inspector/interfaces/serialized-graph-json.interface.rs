use super::{
    edge_interface::Edge, entrypoint_interface::Entrypoint, extras_interface::Extras,
    node_interface::Node, serialized_graph_metadata_interface::SerializedGraphMetadata,
};
use crate::inspector::serialized_graph::SerializedGraphStatus;
use std::collections::BTreeMap;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SerializedGraphJson {
    pub nodes: BTreeMap<String, Node>,
    pub edges: BTreeMap<String, Edge>,
    pub entrypoints: BTreeMap<String, Vec<Entrypoint>>,
    pub extras: Extras,
    pub status: SerializedGraphStatus,
    pub metadata: Option<SerializedGraphMetadata>,
}
