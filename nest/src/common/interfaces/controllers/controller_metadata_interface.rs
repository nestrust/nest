//! Port path for upstream `packages/common/interfaces/controllers/controller-metadata.interface`.

use crate::common::interfaces::version_options_interface::VersionValue;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ControllerMetadataDefinition {
    pub path: Option<String>,
    pub host: Option<String>,
    pub version: Option<VersionValue>,
}
