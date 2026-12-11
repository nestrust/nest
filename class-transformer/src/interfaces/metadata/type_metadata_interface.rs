use crate::interfaces::{TypeHelpOptions, TypeOptions};
use serde_json::Value;
use std::sync::Arc;

pub type TypeFunction = Arc<dyn Fn(Option<TypeHelpOptions>) -> String + Send + Sync>;

#[derive(Clone)]
pub struct TypeMetadata {
    pub target: String,
    pub propertyName: String,
    pub reflectedType: Option<String>,
    pub typeFunction: Option<TypeFunction>,
    pub options: TypeOptions,
    pub defaultValue: Option<Value>,
}
