//! Port path for upstream `packages/common/serializer/decorators/serialize-options.decorator`.

use super::super::class_serializer_constants::CLASS_SERIALIZER_OPTIONS;
use super::super::class_serializer_interfaces::ClassSerializerContextOptions;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SerializerOptionsMetadata {
    pub key: &'static str,
    pub options: ClassSerializerContextOptions,
}

impl SerializerOptionsMetadata {
    pub fn new(options: ClassSerializerContextOptions) -> Self {
        Self {
            key: CLASS_SERIALIZER_OPTIONS,
            options,
        }
    }
}

pub fn serialize_options(options: ClassSerializerContextOptions) -> SerializerOptionsMetadata {
    SerializerOptionsMetadata::new(options)
}
