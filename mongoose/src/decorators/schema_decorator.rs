//! Port map for upstream `lib/decorators/schema.decorator.ts`.

use serde::{Deserialize, Serialize};

use crate::{metadata::SchemaMetadata, storages::TypeMetadataStorage};

pub type SchemaOptions = serde_json::Map<String, serde_json::Value>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SchemaDecorator {
    pub target: String,
    pub options: Option<SchemaOptions>,
}

pub fn Schema(target: impl Into<String>, options: Option<SchemaOptions>) -> SchemaDecorator {
    let decorator = SchemaDecorator {
        target: target.into(),
        options,
    };
    TypeMetadataStorage().addSchemaMetadata(SchemaMetadata {
        target: decorator.target.clone(),
        options: decorator.options.clone(),
        properties: Vec::new(),
    });
    decorator
}
