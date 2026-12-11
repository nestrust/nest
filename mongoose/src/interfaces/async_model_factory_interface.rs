//! Port map for upstream `lib/interfaces/async-model-factory.interface.ts`.

use serde::{Deserialize, Serialize};

use crate::interfaces::model_definition_interface::DiscriminatorOptions;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AsyncModelFactory {
    pub name: String,
    pub collection: Option<String>,
    pub discriminators: Vec<DiscriminatorOptions>,
    pub imports: Vec<String>,
    pub inject: Vec<String>,
}

impl AsyncModelFactory {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            collection: None,
            discriminators: Vec::new(),
            imports: Vec::new(),
            inject: Vec::new(),
        }
    }
}
