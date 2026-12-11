//! 1:1 Rust port placeholder for upstream `utils/normalize-resolver-args.ts`.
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

use serde_json::Value;

pub fn normalizeResolverArgs(args: Vec<Value>) -> Vec<Value> {
    if args.len() == 3 {
        vec![
            args[0].clone(),
            Value::Null,
            args[1].clone(),
            args[2].clone(),
        ]
    } else {
        args
    }
}
