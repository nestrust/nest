//! 1:1 Rust port placeholder for upstream `enums/gql-paramtype.enum.ts`.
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GqlParamtype {
    ROOT,
    ARGS,
    CONTEXT,
    INFO,
}

impl Default for GqlParamtype {
    fn default() -> Self {
        Self::ROOT
    }
}
