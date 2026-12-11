//! Port map for upstream `lib/factories/schema.factory.ts`.

use serde::{Deserialize, Serialize};

use crate::{
    decorators::SchemaOptions, factories::DefinitionsFactory, storages::TypeMetadataStorage,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct MongooseSchema {
    pub definition: serde_json::Map<String, serde_json::Value>,
    pub options: Option<SchemaOptions>,
    pub virtuals: Vec<String>,
}

pub struct SchemaFactory;

impl SchemaFactory {
    pub fn createForClass(target: &str) -> MongooseSchema {
        let schemaDefinition = DefinitionsFactory::createForClass(target);
        let schemaMetadata = TypeMetadataStorage().getSchemaMetadataByTarget(target);
        let mut schema = MongooseSchema {
            definition: schemaDefinition,
            options: schemaMetadata.and_then(|metadata| metadata.options),
            virtuals: Vec::new(),
        };
        crate::factories::VirtualsFactory::inspect(target, &mut schema);
        schema
    }

    pub fn create_for_class(target: &str) -> MongooseSchema {
        Self::createForClass(target)
    }
}
