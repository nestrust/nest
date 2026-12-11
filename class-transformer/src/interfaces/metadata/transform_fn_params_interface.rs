use crate::{enums::TransformationType, interfaces::ClassTransformOptions};
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct TransformFnParams {
    pub value: Value,
    pub key: String,
    pub obj: Value,
    pub r#type: TransformationType,
    pub options: ClassTransformOptions,
}
