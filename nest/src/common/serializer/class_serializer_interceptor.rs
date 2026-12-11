//! Port path for upstream `packages/common/serializer/class-serializer.interceptor`.

use super::class_serializer_interfaces::{ClassSerializerOptions, PlainValue};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassSerializerInterceptor {
    pub options: ClassSerializerOptions,
}

impl ClassSerializerInterceptor {
    pub fn new(options: ClassSerializerOptions) -> Self {
        Self { options }
    }

    pub fn serialize(&self, response: PlainValue) -> PlainValue {
        if !response.is_object_like() || matches!(response, PlainValue::StreamableFile) {
            return response;
        }
        self.transform_to_plain(response)
    }

    pub fn serialize_with_options(
        &self,
        response: PlainValue,
        options: ClassSerializerOptions,
    ) -> PlainValue {
        Self::new(options).serialize(response)
    }

    pub fn transform_to_plain(&self, value: PlainValue) -> PlainValue {
        match value {
            PlainValue::Array(values) => PlainValue::Array(
                values
                    .into_iter()
                    .map(|value| self.transform_to_plain(value))
                    .collect(),
            ),
            PlainValue::Object(entries) => PlainValue::Object(
                entries
                    .into_iter()
                    .filter(|(key, _)| {
                        !self
                            .options
                            .exclude_prefixes
                            .iter()
                            .any(|prefix| key.starts_with(prefix))
                    })
                    .map(|(key, value)| (key, self.transform_to_plain(value)))
                    .collect(),
            ),
            other => other,
        }
    }
}
