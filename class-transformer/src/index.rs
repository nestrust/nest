use crate::{class_transformer::ClassTransformer, interfaces::ClassTransformOptions};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

pub fn classToPlain<T>(
    object: T,
    options: Option<ClassTransformOptions>,
) -> serde_json::Result<Value>
where
    T: Serialize,
{
    ClassTransformer::new().instanceToPlain(object, options)
}

pub fn instanceToPlain<T>(
    object: T,
    options: Option<ClassTransformOptions>,
) -> serde_json::Result<Value>
where
    T: Serialize,
{
    ClassTransformer::new().instanceToPlain(object, options)
}

pub fn classToPlainFromExist<T, P>(
    object: T,
    plainObject: P,
    options: Option<ClassTransformOptions>,
) -> serde_json::Result<Value>
where
    T: Serialize,
    P: Serialize,
{
    ClassTransformer::new().classToPlainFromExist(object, plainObject, options)
}

pub fn plainToClass<T>(
    plain: Value,
    options: Option<ClassTransformOptions>,
) -> serde_json::Result<T>
where
    T: DeserializeOwned + Default + 'static,
{
    ClassTransformer::new().plainToInstance(plain, options)
}

pub fn plainToInstance<T>(
    plain: Value,
    options: Option<ClassTransformOptions>,
) -> serde_json::Result<T>
where
    T: DeserializeOwned + Default + 'static,
{
    ClassTransformer::new().plainToInstance(plain, options)
}

pub fn plainToClassFromExist<T, V>(
    clsObject: T,
    plain: V,
    options: Option<ClassTransformOptions>,
) -> serde_json::Result<T>
where
    T: Serialize + DeserializeOwned + 'static,
    V: Serialize,
{
    ClassTransformer::new().plainToClassFromExist(clsObject, plain, options)
}

pub fn instanceToInstance<T>(
    object: T,
    options: Option<ClassTransformOptions>,
) -> serde_json::Result<T>
where
    T: Serialize + DeserializeOwned,
{
    ClassTransformer::new().instanceToInstance(object, options)
}

pub fn classToClassFromExist<T>(
    object: T,
    fromObject: T,
    options: Option<ClassTransformOptions>,
) -> serde_json::Result<T>
where
    T: Serialize + DeserializeOwned,
{
    ClassTransformer::new().classToClassFromExist(object, fromObject, options)
}

pub fn serialize<T>(object: T, options: Option<ClassTransformOptions>) -> serde_json::Result<String>
where
    T: Serialize,
{
    ClassTransformer::new().serialize(object, options)
}

pub fn deserialize<T>(json: &str, options: Option<ClassTransformOptions>) -> serde_json::Result<T>
where
    T: DeserializeOwned + Default + 'static,
{
    ClassTransformer::new().deserialize(json, options)
}

pub fn deserializeArray<T>(
    json: &str,
    options: Option<ClassTransformOptions>,
) -> serde_json::Result<Vec<T>>
where
    T: DeserializeOwned + Default + 'static,
{
    ClassTransformer::new().deserializeArray(json, options)
}
