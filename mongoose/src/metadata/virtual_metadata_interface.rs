//! Port map for upstream `lib/metadata/virtual-metadata.interface.ts`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VirtualMetadataInterface {
    pub target: String,
    pub name: String,
    pub options: Option<serde_json::Value>,
    pub has_getter: bool,
    pub has_setter: bool,
}
