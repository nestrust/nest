//! 1:1 Rust port placeholder for upstream `plugin/plugin-constants.ts`.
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

pub const GRAPHQL_PACKAGE_NAMESPACE: &str = "GRAPHQL_PACKAGE_NAMESPACE";

pub const GRAPHQL_PACKAGE_NAME: &str = "GRAPHQL_PACKAGE_NAME";

pub const METADATA_FACTORY_NAME: &str = "METADATA_FACTORY_NAME";
