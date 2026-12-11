//! Port map for upstream `lib/factories/definitions.factory.ts`.

use serde_json::{Map, Value, json};

use crate::storages::TypeMetadataStorage;

pub struct DefinitionsFactory;

impl DefinitionsFactory {
    pub fn createForClass(target: &str) -> Map<String, Value> {
        if target.is_empty() {
            panic!(
                "Target class \"{target}\" passed in to the \"DefinitionsFactory#createForClass()\" method is \"undefined\"."
            );
        }

        let mut schemaDefinition = Map::new();
        if let Some(schemaMetadata) = TypeMetadataStorage().getSchemaMetadataByTarget(target) {
            for item in schemaMetadata.properties {
                let options = Self::inspectTypeDefinition(item.options);
                schemaDefinition.insert(item.propertyKey, options);
            }
        }
        schemaDefinition
    }

    pub fn create_for_class(target: &str) -> Map<String, Value> {
        Self::createForClass(target)
    }

    pub fn inspectTypeDefinition(optionsOrType: crate::decorators::PropOptions) -> Value {
        match optionsOrType {
            crate::decorators::PropOptions::Type(kind) => json!({ "type": kind }),
            crate::decorators::PropOptions::Definition(value) => value,
            crate::decorators::PropOptions::Array(values) => Value::Array(
                values
                    .into_iter()
                    .map(Self::inspectTypeDefinition)
                    .collect(),
            ),
        }
    }

    pub fn inspectRef(_optionsOrType: &mut Value) {}

    pub fn isPrimitive(r#type: &str) -> bool {
        matches!(
            r#type,
            "Boolean" | "Number" | "String" | "Map" | "Date" | "Buffer" | "BigInt"
        )
    }

    pub fn isMongooseSchemaType(_schema_type: &str) -> bool {
        false
    }
}
