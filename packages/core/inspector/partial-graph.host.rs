use super::{
    interfaces::serialized_graph_json_interface::SerializedGraphJson,
    serialized_graph::SerializedGraph,
};
use std::sync::{Arc, LazyLock, RwLock};
static PARTIAL: LazyLock<RwLock<Option<Arc<SerializedGraph>>>> =
    LazyLock::new(|| RwLock::new(None));
pub struct PartialGraphHost;
impl PartialGraphHost {
    pub fn register(graph: Arc<SerializedGraph>) {
        *PARTIAL.write().unwrap() = Some(graph);
    }
    pub fn toJSON() -> Option<SerializedGraphJson> {
        PARTIAL.read().unwrap().as_ref().map(|g| g.toJSON())
    }
    pub fn toString() -> Option<String> {
        PARTIAL.read().unwrap().as_ref().map(|g| g.toString())
    }
}
