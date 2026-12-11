use crate::{
    interfaces::{ExposeMetadata, ExposeOptions},
    storage::withDefaultMetadataStorageMut,
};

pub fn Expose(
    target: impl Into<String>,
    propertyName: Option<impl Into<String>>,
    options: ExposeOptions,
) {
    withDefaultMetadataStorageMut(|storage| {
        storage.addExposeMetadata(ExposeMetadata {
            target: target.into(),
            propertyName: propertyName.map(Into::into),
            options,
        });
    });
}
