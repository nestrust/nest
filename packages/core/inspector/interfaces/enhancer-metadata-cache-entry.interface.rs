use crate::injector::instance_wrapper::{InjectionToken, InstanceWrapper};
use std::sync::Arc;
#[derive(Clone)]
pub struct EnhancerMetadataCacheEntry {
    pub targetNodeId: Option<String>,
    pub moduleToken: String,
    pub classRef: InjectionToken,
    pub methodKey: Option<String>,
    pub enhancerRef: Option<String>,
    pub enhancerInstanceWrapper: Option<Arc<InstanceWrapper>>,
    pub subtype: String,
}
