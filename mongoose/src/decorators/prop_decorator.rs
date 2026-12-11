//! Port map for upstream `lib/decorators/prop.decorator.ts`.

use serde::{Deserialize, Serialize};

use crate::{
    errors::CannotDetermineTypeError, metadata::PropertyMetadata, storages::TypeMetadataStorage,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PropOptions {
    Type(String),
    Definition(serde_json::Value),
    Array(Vec<PropOptions>),
}

impl Default for PropOptions {
    fn default() -> Self {
        Self::Definition(serde_json::json!({}))
    }
}

pub fn Prop(
    target: impl Into<String>,
    propertyKey: impl Into<String>,
    options: Option<PropOptions>,
) -> Result<PropertyMetadata, CannotDetermineTypeError> {
    let target = target.into();
    let propertyKey = propertyKey.into();
    let options = options.ok_or_else(|| CannotDetermineTypeError::new(&target, &propertyKey))?;
    let metadata = PropertyMetadata {
        target,
        propertyKey,
        options,
    };
    TypeMetadataStorage().addPropertyMetadata(metadata.clone());
    Ok(metadata)
}
