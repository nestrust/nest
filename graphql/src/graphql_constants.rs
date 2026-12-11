//! 1:1 Rust port placeholder for upstream `graphql.constants.ts`.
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

pub const RESOLVER_TYPE_METADATA: &str = "RESOLVER_TYPE_METADATA";

pub const RESOLVER_NAME_METADATA: &str = "RESOLVER_NAME_METADATA";

pub const RESOLVER_PROPERTY_METADATA: &str = "RESOLVER_PROPERTY_METADATA";

pub const FIELD_RESOLVER_MIDDLEWARE_METADATA: &str = "FIELD_RESOLVER_MIDDLEWARE_METADATA";

pub const RESOLVER_DELEGATE_METADATA: &str = "RESOLVER_DELEGATE_METADATA";

pub const SCALAR_NAME_METADATA: &str = "SCALAR_NAME_METADATA";

pub const SCALAR_TYPE_METADATA: &str = "SCALAR_TYPE_METADATA";

pub const PARAM_ARGS_METADATA: &str = "PARAM_ARGS_METADATA";

pub const SUBSCRIPTION_OPTIONS_METADATA: &str = "SUBSCRIPTION_OPTIONS_METADATA";

pub const CLASS_TYPE_METADATA: &str = "CLASS_TYPE_METADATA";

pub const RESOLVER_REFERENCE_KEY: &str = "RESOLVER_REFERENCE_KEY";

pub const RESOLVER_REFERENCE_METADATA: &str = "RESOLVER_REFERENCE_METADATA";

pub const FIELD_TYPENAME: &str = "FIELD_TYPENAME";

pub const GRAPHQL_MODULE_OPTIONS: &str = "GRAPHQL_MODULE_OPTIONS";

pub const GRAPHQL_MODULE_ID: &str = "GRAPHQL_MODULE_ID";

pub const SUBSCRIPTION_TYPE: &str = "SUBSCRIPTION_TYPE";

pub const DEFINITIONS_FILE_HEADER: &str = "DEFINITIONS_FILE_HEADER";

pub const GRAPHQL_SDL_FILE_HEADER: &str = "GRAPHQL_SDL_FILE_HEADER";

pub const GRAPHQL_SDL_FILE_END: &str = "GRAPHQL_SDL_FILE_END";
