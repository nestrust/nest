//! Option metadata inspired by upstream `packages/common/serializer`.

pub mod class_serializer_constants;
pub mod class_serializer_interceptor;
pub mod class_serializer_interfaces;
pub mod decorators;

pub use class_serializer_constants::CLASS_SERIALIZER_OPTIONS;
pub use class_serializer_interceptor::ClassSerializerInterceptor;
pub use class_serializer_interfaces::{
    ClassSerializerContextOptions, ClassSerializerOptions, PlainValue,
};
pub use decorators::*;
