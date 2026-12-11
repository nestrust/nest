use crate::{
    interfaces::{TransformFn, TransformMetadata, TransformOptions},
    storage::withDefaultMetadataStorageMut,
};

pub fn Transform(
    target: impl Into<String>,
    propertyName: impl Into<String>,
    transformFn: TransformFn,
    options: TransformOptions,
) {
    withDefaultMetadataStorageMut(|storage| {
        storage.addTransformMetadata(TransformMetadata {
            target: target.into(),
            propertyName: propertyName.into(),
            transformFn,
            options,
        });
    });
}
