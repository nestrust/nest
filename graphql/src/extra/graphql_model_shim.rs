//! 1:1 Rust port placeholder for upstream `extra/graphql-model-shim.ts`.
//!
//! The original NestJS file relies on TypeScript decorators/reflection. This
//! Rust module preserves the public symbol names and path while concrete
//! behavior is implemented in crate-level runtime modules where Rust has
//! equivalent primitives.

#![allow(
    dead_code,
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals
)]

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub fn ArgsType() -> Value {
    Value::Null
}

pub fn Directive() -> Value {
    Value::Null
}

pub fn Extensions() -> Value {
    Value::Null
}

pub fn Field() -> Value {
    Value::Null
}

pub fn HideField() -> Value {
    Value::Null
}

pub fn InputType() -> Value {
    Value::Null
}

pub fn InterfaceType() -> Value {
    Value::Null
}

pub fn ObjectType() -> Value {
    Value::Null
}

pub fn Scalar() -> Value {
    Value::Null
}

pub fn dummyFn() -> Value {
    Value::Null
}

pub fn createUnionType() -> Value {
    Value::Null
}

pub fn registerEnumType() -> Value {
    Value::Null
}
