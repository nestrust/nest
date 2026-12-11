//! Source: nestjs-upstream/packages/core/inspector/interfaces/enhancer-metadata-cache-entry.interface.ts.

use crate::core::metadata::InjectionToken;

use super::EnhancerSubtype;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnhancerMetadataCacheEntry {
    pub target_node_id: Option<String>,
    pub module_token: String,
    pub class_ref: InjectionToken,
    pub method_key: Option<String>,
    pub enhancer_ref: Option<String>,
    pub enhancer_instance_wrapper_token: Option<InjectionToken>,
    pub subtype: EnhancerSubtype,
}
