//! Rust port scaffold for NestJS packages.
//!
//! This crate maps the upstream `nestjs/nest` framework packages into Rust:
//!
//! - [`common`] models the public contracts from `packages/common`.
//! - [`core`] models runtime orchestration from `packages/core`.
//!
//! The port keeps Nest's module, dependency injection, routing, lifecycle, and
//! adapter concepts while replacing TypeScript decorators and runtime
//! reflection with Rust metadata builders and future proc macros.

extern crate self as nest;

pub mod common;
pub mod core;
pub mod microservices;
pub mod platform_actix;
pub mod platform_axum;
pub mod platform_socket_io;
pub mod platform_ws;
pub mod testing;
pub mod websockets;

pub use nest_macros::{Controller, Injectable, Module};

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
