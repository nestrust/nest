//! Rust port of `@nestjs/mapped-types`.
//!
//! Source baseline: `mapped-types-upstream` package `@nestjs/mapped-types` 2.1.1.

#![allow(non_snake_case, non_camel_case_types, dead_code)]

pub mod intersection_type_helper;
pub mod mapped_type_interface;
pub mod omit_type_helper;
pub mod partial_type_helper;
pub mod pick_type_helper;
pub mod type_helpers_utils;
pub mod types;

pub use intersection_type_helper::IntersectionType;
pub use mapped_type_interface::{
    MappedField, MappedType, TransformationKind, TransformationMetadata, ValidationError,
    ValidationMetadata, ValidationRule,
};
pub use omit_type_helper::OmitType;
pub use partial_type_helper::{PartialType, PartialTypeOptions};
pub use pick_type_helper::PickType;
pub use type_helpers_utils::{
    applyIsOptionalDecorator, applyValidateIfDefinedDecorator, inheritPropertyInitializers,
    inheritTransformationMetadata, inheritValidationMetadata,
};
