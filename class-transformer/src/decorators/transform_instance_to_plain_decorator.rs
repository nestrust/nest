use crate::{class_transformer::ClassTransformer, interfaces::ClassTransformOptions};
use serde::Serialize;

pub fn TransformInstanceToPlain<T>(
    value: T,
    params: Option<ClassTransformOptions>,
) -> serde_json::Result<serde_json::Value>
where
    T: Serialize,
{
    ClassTransformer::new().instanceToPlain(value, params)
}
