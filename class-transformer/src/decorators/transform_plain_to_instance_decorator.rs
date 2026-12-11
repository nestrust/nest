use crate::{class_transformer::ClassTransformer, interfaces::ClassTransformOptions};
use serde::de::DeserializeOwned;

pub fn TransformPlainToInstance<T>(
    value: serde_json::Value,
    params: Option<ClassTransformOptions>,
) -> serde_json::Result<T>
where
    T: DeserializeOwned + Default + 'static,
{
    ClassTransformer::new().plainToInstance(value, params)
}
