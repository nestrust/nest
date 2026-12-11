//! Port map for upstream `lib/metadata/schema-metadata.interface.ts`.

use serde::{Deserialize, Serialize};

use crate::{decorators::SchemaOptions, metadata::PropertyMetadata};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SchemaMetadata {
    pub target: String,
    pub options: Option<SchemaOptions>,
    pub properties: Vec<PropertyMetadata>,
}
