//! Port map for upstream `lib/metadata/property-metadata.interface.ts`.

use serde::{Deserialize, Serialize};

use crate::decorators::PropOptions;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropertyMetadata {
    pub target: String,
    pub propertyKey: String,
    pub options: PropOptions,
}
