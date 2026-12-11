use crate::{
    interfaces::{TypeFunction, TypeMetadata, TypeOptions},
    storage::withDefaultMetadataStorageMut,
};
use serde_json::Value;

pub fn Type(
    target: impl Into<String>,
    propertyName: impl Into<String>,
    reflectedType: Option<impl Into<String>>,
    typeFunction: Option<TypeFunction>,
    options: TypeOptions,
    defaultValue: Option<Value>,
) {
    withDefaultMetadataStorageMut(|storage| {
        storage.addTypeMetadata(TypeMetadata {
            target: target.into(),
            propertyName: propertyName.into(),
            reflectedType: reflectedType.map(Into::into),
            typeFunction,
            options,
            defaultValue,
        });
    });
}
