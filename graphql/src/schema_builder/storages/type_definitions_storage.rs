//! 1:1 Rust port placeholder for upstream `schema-builder/storages/type-definitions.storage.ts`.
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

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TypeDefinitionsStorage {
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GqlInputTypeKey {
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GqlInputType {
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GqlOutputTypeKey {
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GqlOutputType {
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}
