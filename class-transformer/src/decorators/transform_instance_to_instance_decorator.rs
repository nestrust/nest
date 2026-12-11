use crate::{class_transformer::ClassTransformer, interfaces::ClassTransformOptions};
use serde::{Serialize, de::DeserializeOwned};

pub fn TransformInstanceToInstance<T>(
    value: T,
    params: Option<ClassTransformOptions>,
) -> serde_json::Result<T>
where
    T: Serialize + DeserializeOwned,
{
    ClassTransformer::new().instanceToInstance(value, params)
}
