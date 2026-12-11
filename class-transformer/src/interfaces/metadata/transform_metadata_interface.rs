use crate::interfaces::{TransformFnParams, TransformOptions};
use serde_json::Value;
use std::sync::Arc;

pub type TransformFn = Arc<dyn Fn(TransformFnParams) -> Value + Send + Sync>;

#[derive(Clone)]
pub struct TransformMetadata {
    pub target: String,
    pub propertyName: String,
    pub transformFn: TransformFn,
    pub options: TransformOptions,
}
