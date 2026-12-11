//! Source: nestjs-upstream/packages/core/inspector/serialized-graph.ts.

use std::collections::BTreeMap;

use super::{
    AttachedEnhancerDefinition, DeterministicUuidRegistry, Edge, Entrypoint, Extras, Node,
    OrphanedEnhancerDefinition, SerializedGraphJson, SerializedGraphMetadata,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SerializedGraph {
    nodes: BTreeMap<String, Node>,
    edges: BTreeMap<String, Edge>,
    entrypoints: BTreeMap<String, Vec<Entrypoint>>,
    extras: Extras,
    status: SerializedGraphStatus,
    metadata: Option<SerializedGraphMetadata>,
}

impl Default for SerializedGraph {
    fn default() -> Self {
        Self {
            nodes: BTreeMap::new(),
            edges: BTreeMap::new(),
            entrypoints: BTreeMap::new(),
            extras: Extras::default(),
            status: SerializedGraphStatus::Complete,
            metadata: None,
        }
    }
}

impl SerializedGraph {
    pub fn set_status(&mut self, status: SerializedGraphStatus) {
        self.status = status;
    }

    pub fn set_metadata(&mut self, metadata: SerializedGraphMetadata) {
        self.metadata = Some(metadata);
    }

    pub fn insert_node(&mut self, mut node: Node) -> &Node {
        if node.metadata.is_internal_provider() {
            node.metadata.set_internal(true);
        }
        let id = node.id.clone();
        self.nodes.entry(id).or_insert(node)
    }

    pub fn insert_edge(&mut self, mut edge: Edge) -> &Edge {
        if edge.id.is_empty() {
            edge.id = self.generate_uuid_by_edge_definition(&edge);
        }
        if edge.metadata.touches_internal_provider() {
            edge.metadata.set_internal(true);
        }
        let id = edge.id.clone();
        self.edges.insert(id.clone(), edge);
        self.edges.get(&id).expect("inserted edge must exist")
    }

    pub fn insert_entrypoint(&mut self, definition: Entrypoint, parent_id: impl Into<String>) {
        self.entrypoints
            .entry(parent_id.into())
            .or_default()
            .push(definition);
    }

    pub fn insert_orphaned_enhancer(&mut self, entry: OrphanedEnhancerDefinition) {
        self.extras.orphaned_enhancers.push(entry);
    }

    pub fn insert_attached_enhancer(&mut self, node_id: impl Into<String>) {
        self.extras
            .attached_enhancers
            .push(AttachedEnhancerDefinition {
                node_id: node_id.into(),
            });
    }

    pub fn get_node_by_id(&self, id: &str) -> Option<&Node> {
        self.nodes.get(id)
    }

    pub fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.nodes.values()
    }

    pub fn edges(&self) -> impl Iterator<Item = &Edge> {
        self.edges.values()
    }

    pub fn extras(&self) -> &Extras {
        &self.extras
    }

    pub fn to_json(&self) -> SerializedGraphJson {
        SerializedGraphJson {
            nodes: self.nodes.clone(),
            edges: self.edges.clone(),
            entrypoints: self.entrypoints.clone(),
            extras: self.extras.clone(),
            status: Some(self.status),
            metadata: self.metadata.clone(),
        }
    }

    pub fn to_json_string(&self) -> String {
        let nodes = self
            .nodes
            .iter()
            .map(|(id, node)| format!("{}:{}", json_string(id), node.to_json_string()))
            .collect::<Vec<_>>()
            .join(",");
        let edges = self
            .edges
            .iter()
            .map(|(id, edge)| format!("{}:{}", json_string(id), edge.to_json_string()))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{{\"nodes\":{{{nodes}}},\"edges\":{{{edges}}},\"entrypoints\":{{}},\"extras\":{},\"status\":{}}}",
            self.extras.to_json_string(),
            json_string(self.status.as_str())
        )
    }

    pub fn to_debug_string(&self) -> String {
        let nodes = self
            .nodes
            .values()
            .map(|node| format!("node:{}:{}", node.id, node.metadata.kind_label()));
        let edges = self.edges.values().map(|edge| {
            format!(
                "edge:{}->{}:{}",
                edge.source,
                edge.target,
                edge.metadata.kind_label()
            )
        });

        nodes.chain(edges).collect::<Vec<_>>().join("\n")
    }

    fn generate_uuid_by_edge_definition(&self, edge: &Edge) -> String {
        DeterministicUuidRegistry::get(edge.deterministic_payload())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SerializedGraphStatus {
    Partial,
    Complete,
}

impl SerializedGraphStatus {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Partial => "partial",
            Self::Complete => "complete",
        }
    }
}

fn json_string(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len() + 2);
    escaped.push('"');
    for ch in value.chars() {
        match ch {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            ch if ch.is_control() => escaped.push_str(&format!("\\u{:04x}", ch as u32)),
            ch => escaped.push(ch),
        }
    }
    escaped.push('"');
    escaped
}
