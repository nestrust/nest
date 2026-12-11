//! Rust port of `@nestjs/class-transformer`.
//!
//! Source baseline: `class-transformer-upstream` package `@nestjs/class-transformer` 0.5.1.

#![allow(non_snake_case, non_camel_case_types, dead_code)]

pub mod class_transformer;
pub mod constants;
pub mod decorators;
pub mod enums;
pub mod index;
pub mod interfaces;
pub mod metadata_storage;
pub mod storage;
pub mod transform_operation_executor;
pub mod utils;

pub use class_transformer::ClassTransformer;
pub use class_transformer_macros::TransformDto;
pub use decorators::*;
pub use enums::*;
pub use index::*;
pub use interfaces::*;
pub use metadata_storage::MetadataStorage;
pub use storage::{
    defaultMetadataStorage, withDefaultMetadataStorage, withDefaultMetadataStorageMut,
};

#[cfg(test)]
mod tests {
    use super::*;
    use once_cell::sync::Lazy;
    use parking_lot::Mutex;
    use serde::{Deserialize, Serialize};
    use serde_json::json;

    static TEST_LOCK: Lazy<Mutex<()>> = Lazy::new(|| Mutex::new(()));

    #[derive(Debug, Default, Serialize, Deserialize, PartialEq)]
    struct User {
        id: u64,
        name: String,
    }

    #[test]
    fn instance_to_plain_uses_expose_name() {
        let _guard = TEST_LOCK.lock();
        storage::withDefaultMetadataStorageMut(|storage| storage.clear());
        Expose(
            std::any::type_name::<User>(),
            Some("name"),
            ExposeOptions {
                name: Some("displayName".to_string()),
                ..Default::default()
            },
        );

        let value = instanceToPlain(
            User {
                id: 1,
                name: "Ada".to_string(),
            },
            None,
        )
        .unwrap();

        assert_eq!(value, json!({ "id": 1, "displayName": "Ada" }));
    }

    #[test]
    fn plain_to_instance_uses_expose_name() {
        let _guard = TEST_LOCK.lock();
        storage::withDefaultMetadataStorageMut(|storage| storage.clear());
        Expose(
            std::any::type_name::<User>(),
            Some("name"),
            ExposeOptions {
                name: Some("displayName".to_string()),
                ..Default::default()
            },
        );

        let user: User = plainToInstance(json!({ "id": 1, "displayName": "Ada" }), None).unwrap();

        assert_eq!(
            user,
            User {
                id: 1,
                name: "Ada".to_string()
            }
        );
    }

    #[test]
    fn excludes_registered_properties() {
        let _guard = TEST_LOCK.lock();
        storage::withDefaultMetadataStorageMut(|storage| storage.clear());
        Exclude(
            std::any::type_name::<User>(),
            Some("id"),
            ExcludeOptions::default(),
        );

        let value = instanceToPlain(
            User {
                id: 1,
                name: "Ada".to_string(),
            },
            None,
        )
        .unwrap();

        assert_eq!(value, json!({ "name": "Ada" }));
    }
}
