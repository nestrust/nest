//! Port map for upstream `lib/decorators/virtual.decorator.ts`.

use serde::{Deserialize, Serialize};

use crate::{metadata::VirtualMetadataInterface, storages::TypeMetadataStorage};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct VirtualOptions {
    pub options: Option<serde_json::Value>,
    pub subPath: Option<String>,
    pub get: bool,
    pub set: bool,
}

pub fn Virtual(
    target: impl Into<String>,
    propertyKey: impl Into<String>,
    options: Option<VirtualOptions>,
) -> VirtualMetadataInterface {
    let options = options.unwrap_or_default();
    let property_key = propertyKey.into();
    let name = match options.subPath.as_deref() {
        Some(sub_path) if !sub_path.is_empty() => format!("{property_key}.{sub_path}"),
        _ => property_key,
    };
    let metadata = VirtualMetadataInterface {
        target: target.into(),
        name,
        options: options.options,
        has_getter: options.get,
        has_setter: options.set,
    };
    TypeMetadataStorage().addVirtualMetadata(metadata.clone());
    metadata
}
