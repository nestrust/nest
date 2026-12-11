use crate::metadata_storage::MetadataStorage;
use once_cell::sync::Lazy;
use parking_lot::RwLock;

pub static DEFAULT_METADATA_STORAGE: Lazy<RwLock<MetadataStorage>> =
    Lazy::new(|| RwLock::new(MetadataStorage::default()));

pub fn withDefaultMetadataStorage<R>(f: impl FnOnce(&MetadataStorage) -> R) -> R {
    let storage = DEFAULT_METADATA_STORAGE.read();
    f(&storage)
}

pub fn withDefaultMetadataStorageMut<R>(f: impl FnOnce(&mut MetadataStorage) -> R) -> R {
    let mut storage = DEFAULT_METADATA_STORAGE.write();
    f(&mut storage)
}

pub fn defaultMetadataStorage() -> &'static RwLock<MetadataStorage> {
    &DEFAULT_METADATA_STORAGE
}
