//! Upstream source: `../nest-cli/lib/schematics/collection.factory.ts`.

pub type CollectionInstance = super::CollectionInstance;

pub fn create(collection: impl Into<String>) -> CollectionInstance {
    super::CollectionFactory::create(collection)
}
