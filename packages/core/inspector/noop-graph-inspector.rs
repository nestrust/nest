use super::interfaces::{
    enhancer_metadata_cache_entry_interface::EnhancerMetadataCacheEntry,
    entrypoint_interface::Entrypoint, extras_interface::OrphanedEnhancerDefinition,
    serialized_graph_metadata_interface::GraphCause,
};
use crate::injector::{instance_wrapper::InstanceWrapper, module::Module};
use std::sync::Arc;
/// Disabled graph collection; the factory skips the real inspector when snapshot is false.
pub struct NoopGraphInspector;
impl NoopGraphInspector {
    pub fn inspectModules(&self, _: Option<Vec<Arc<Module>>>) {}
    pub fn registerPartial(&self, _: GraphCause) {}
    pub fn inspectInstanceWrapper(&self, _: &InstanceWrapper, _: &Module) {}
    pub fn insertEnhancerMetadataCache(&self, _: EnhancerMetadataCacheEntry) {}
    pub fn insertOrphanedEnhancer(&self, _: OrphanedEnhancerDefinition) {}
    pub fn insertAttachedEnhancer(&self, _: &InstanceWrapper) {}
    pub fn insertEntrypointDefinition(&self, _: Entrypoint, _: &str) {}
    pub fn insertClassNode(&self, _: &Module, _: &InstanceWrapper, _: &str) {}
}
