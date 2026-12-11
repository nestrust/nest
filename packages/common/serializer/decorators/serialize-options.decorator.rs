use crate::serializer::{
    ClassSerializerContextOptions, StandardSchemaSerializerContextOptions, response::fromJson,
};
use crate::{MetadataValue, contracts::json_value::to_json};

#[derive(Clone, Default)]
pub struct SerializeOptionsValue {
    pub class: Option<ClassSerializerContextOptions>,
    pub standard: Option<StandardSchemaSerializerContextOptions>,
}
impl From<ClassSerializerContextOptions> for SerializeOptionsValue {
    fn from(class: ClassSerializerContextOptions) -> Self {
        Self {
            class: Some(class),
            standard: None,
        }
    }
}
impl From<StandardSchemaSerializerContextOptions> for SerializeOptionsValue {
    fn from(standard: StandardSchemaSerializerContextOptions) -> Self {
        Self {
            class: None,
            standard: Some(standard),
        }
    }
}
/// Metadata value for use with the controller macro's SetMetadata attribute.
pub fn SerializeOptions(options: impl Into<SerializeOptionsValue>) -> MetadataValue {
    let options = options.into();
    let mut value = match options
        .class
        .and_then(|value| serde_json::to_value(value).ok())
    {
        Some(serde_json::Value::Object(value)) => value,
        _ => serde_json::Map::new(),
    };
    if let Some(standard) = options.standard {
        if let Some(schema) = standard.schema {
            value.insert("schema".into(), serde_json::Value::String(schema));
        }
        if let Some(options) = standard
            .validateOptions
            .and_then(|value| to_json(&value).ok())
        {
            value.insert("validateOptions".into(), options);
        }
    }
    fromJson(serde_json::Value::Object(value))
}
