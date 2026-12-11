use crate::{MetadataValue, NativeMetadataEntry};

pub fn SetMetadata(key: impl Into<String>, value: impl Into<MetadataValue>) -> NativeMetadataEntry {
    NativeMetadataEntry {
        key: key.into(),
        method: None,
        value: value.into(),
    }
}
