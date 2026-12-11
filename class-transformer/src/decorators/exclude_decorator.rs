use crate::{
    interfaces::{ExcludeMetadata, ExcludeOptions},
    storage::withDefaultMetadataStorageMut,
};

pub fn Exclude(
    target: impl Into<String>,
    propertyName: Option<impl Into<String>>,
    options: ExcludeOptions,
) {
    withDefaultMetadataStorageMut(|storage| {
        storage.addExcludeMetadata(ExcludeMetadata {
            target: target.into(),
            propertyName: propertyName.map(Into::into),
            options,
        });
    });
}
