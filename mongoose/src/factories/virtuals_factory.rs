//! Port map for upstream `lib/factories/virtuals.factory.ts`.

use crate::{factories::schema_factory::MongooseSchema, storages::TypeMetadataStorage};

pub struct VirtualsFactory;

impl VirtualsFactory {
    pub fn inspect(target: &str, schema: &mut MongooseSchema) {
        for virtual_metadata in TypeMetadataStorage().getVirtualsMetadataByTarget(target) {
            schema.virtuals.push(virtual_metadata.name);
        }
    }
}
