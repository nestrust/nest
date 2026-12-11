//! Port map for upstream `lib/storages/type-metadata.storage.ts`.

use std::sync::{Mutex, MutexGuard};

use once_cell::sync::Lazy;

use crate::{
    metadata::{PropertyMetadata, SchemaMetadata, VirtualMetadataInterface},
    utils::isTargetEqual,
};

#[derive(Debug, Default)]
pub struct TypeMetadataStorageHost {
    schemas: Mutex<Vec<SchemaMetadata>>,
    properties: Mutex<Vec<PropertyMetadata>>,
    virtuals: Mutex<Vec<VirtualMetadataInterface>>,
}

impl TypeMetadataStorageHost {
    pub fn addPropertyMetadata(&self, metadata: PropertyMetadata) {
        self.properties
            .lock()
            .expect("metadata lock")
            .insert(0, metadata);
    }

    pub fn addSchemaMetadata(&self, mut metadata: SchemaMetadata) {
        self.compileClassMetadata(&mut metadata);
        self.schemas.lock().expect("metadata lock").push(metadata);
    }

    pub fn addVirtualMetadata(&self, metadata: VirtualMetadataInterface) {
        self.virtuals.lock().expect("metadata lock").push(metadata);
    }

    pub fn getSchemaMetadataByTarget(&self, target: &str) -> Option<SchemaMetadata> {
        self.schemas
            .lock()
            .expect("metadata lock")
            .iter()
            .find(|item| item.target == target)
            .cloned()
    }

    pub fn getVirtualsMetadataByTarget(&self, targetFilter: &str) -> Vec<VirtualMetadataInterface> {
        self.virtuals
            .lock()
            .expect("metadata lock")
            .iter()
            .filter(|item| item.target == targetFilter)
            .cloned()
            .collect()
    }

    pub fn clear(&self) {
        self.schemas.lock().expect("metadata lock").clear();
        self.properties.lock().expect("metadata lock").clear();
        self.virtuals.lock().expect("metadata lock").clear();
    }

    pub fn schemas(&self) -> MutexGuard<'_, Vec<SchemaMetadata>> {
        self.schemas.lock().expect("metadata lock")
    }

    fn compileClassMetadata(&self, metadata: &mut SchemaMetadata) {
        if metadata.properties.is_empty() {
            metadata.properties = self.getClassFieldsByPredicate(&metadata.target);
        }
    }

    fn getClassFieldsByPredicate(&self, target: &str) -> Vec<PropertyMetadata> {
        self.properties
            .lock()
            .expect("metadata lock")
            .iter()
            .filter(|item| isTargetEqual(&item.target, target))
            .cloned()
            .collect()
    }
}

static TYPE_METADATA_STORAGE: Lazy<TypeMetadataStorageHost> =
    Lazy::new(TypeMetadataStorageHost::default);

pub fn TypeMetadataStorage() -> &'static TypeMetadataStorageHost {
    &TYPE_METADATA_STORAGE
}
