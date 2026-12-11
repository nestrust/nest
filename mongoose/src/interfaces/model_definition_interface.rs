//! Port map for upstream `lib/interfaces/model-definition.interface.ts`.

use serde::{Deserialize, Serialize};

use crate::factories::schema_factory::MongooseSchema;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiscriminatorOptions {
    pub name: String,
    pub schema: MongooseSchema,
    pub value: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelDefinition {
    pub name: String,
    pub schema: MongooseSchema,
    pub collection: Option<String>,
    pub discriminators: Vec<DiscriminatorOptions>,
}

impl ModelDefinition {
    pub fn new(name: impl Into<String>, schema: MongooseSchema) -> Self {
        Self {
            name: name.into(),
            schema,
            collection: None,
            discriminators: Vec::new(),
        }
    }
}
