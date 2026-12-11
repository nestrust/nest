//! 1-1 interface modules for `packages/core/inspector/interfaces`.

pub mod edge_interface;
pub mod enhancer_metadata_cache_entry_interface;
pub mod entrypoint_interface;
pub mod extras_interface;
pub mod node_interface;
pub mod serialized_graph_json_interface;
pub mod serialized_graph_metadata_interface;

pub use edge_interface::{Edge, EdgeMetadata, InjectionType};
pub use enhancer_metadata_cache_entry_interface::EnhancerMetadataCacheEntry;
pub use entrypoint_interface::{
    Entrypoint, EntrypointMetadata, HttpEntrypointMetadata, MiddlewareEntrypointMetadata,
};
pub use extras_interface::{
    AttachedEnhancerDefinition, EnhancerDefinition, EnhancerSubtype, Extras,
    OrphanedEnhancerDefinition,
};
pub use node_interface::{
    ClassNodeMetadata, ClassNodeType, ModuleNodeMetadata, Node, NodeMetadata,
};
pub use serialized_graph_json_interface::SerializedGraphJson;
pub use serialized_graph_metadata_interface::{
    SerializedGraphCause, SerializedGraphCauseType, SerializedGraphMetadata,
};
