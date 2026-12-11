#![allow(dead_code)]

use class_transformer::{
    ExposeOptions, TransformDto, TransformationType, withDefaultMetadataStorage,
    withDefaultMetadataStorageMut,
};

#[derive(TransformDto)]
struct UserDto {
    #[expose(name = "displayName")]
    name: String,
    #[exclude]
    password: String,
}

#[test]
fn transform_dto_registers_expose_and_exclude_metadata() {
    withDefaultMetadataStorageMut(|storage| storage.clear());

    UserDto::register_transformer_metadata();

    let target = std::any::type_name::<UserDto>();
    let expose = withDefaultMetadataStorage(|storage| storage.findExposeMetadata(target, "name"))
        .expect("name expose metadata");
    assert_eq!(
        expose.options,
        ExposeOptions {
            name: Some("displayName".to_string()),
            ..Default::default()
        }
    );

    let excluded = withDefaultMetadataStorage(|storage| {
        storage.getExcludedProperties(target, TransformationType::CLASS_TO_PLAIN)
    });
    assert_eq!(excluded, vec!["password".to_string()]);
}
