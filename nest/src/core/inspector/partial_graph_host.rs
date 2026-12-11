//! Source: nestjs-upstream/packages/core/inspector/partial-graph.host.ts.

use std::sync::{Mutex, OnceLock};

use super::{SerializedGraph, SerializedGraphJson};

static PARTIAL_GRAPH: OnceLock<Mutex<Option<SerializedGraph>>> = OnceLock::new();

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PartialGraphHost;

impl PartialGraphHost {
    pub fn register(partial_graph: SerializedGraph) {
        *PARTIAL_GRAPH
            .get_or_init(|| Mutex::new(None))
            .lock()
            .expect("partial graph mutex poisoned") = Some(partial_graph);
    }

    pub fn to_json() -> Option<SerializedGraphJson> {
        PARTIAL_GRAPH
            .get_or_init(|| Mutex::new(None))
            .lock()
            .expect("partial graph mutex poisoned")
            .as_ref()
            .map(SerializedGraph::to_json)
    }

    pub fn to_string() -> Option<String> {
        PARTIAL_GRAPH
            .get_or_init(|| Mutex::new(None))
            .lock()
            .expect("partial graph mutex poisoned")
            .as_ref()
            .map(SerializedGraph::to_json_string)
    }

    pub fn clear() {
        *PARTIAL_GRAPH
            .get_or_init(|| Mutex::new(None))
            .lock()
            .expect("partial graph mutex poisoned") = None;
    }
}
