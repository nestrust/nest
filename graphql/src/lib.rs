//! Rust port of `@nestjs/graphql`.
//!
//! Source baseline: `graphql-upstream/packages/graphql` package
//! `@nestjs/graphql` 13.4.2.
//!
//! The upstream package is built on `graphql-js`, `@graphql-tools/*`,
//! decorators, and reflection metadata. This crate keeps the same traceable
//! module/file layout and replaces the GraphQL runtime with `async-graphql`.

#![allow(non_snake_case, non_camel_case_types, unused_imports, dead_code)]

pub mod decorators;
pub mod drivers;
pub mod enums;
pub mod extra;
pub mod factories;
pub mod federation;
pub mod graphql_ast_explorer;
pub mod graphql_constants;
pub mod graphql_definitions_factory;
pub mod graphql_factory;
pub mod graphql_module;
pub mod graphql_schema_builder;
pub mod graphql_schema_host;
pub mod graphql_types_loader;
pub mod interfaces;
pub mod plugin;
pub mod scalars;
pub mod schema_builder;
pub mod services;
pub mod tokens;
pub mod type_factories;
pub mod type_helpers;
pub mod utils;

mod runtime;

pub use async_graphql::{
    EmptyMutation, EmptySubscription, Request, Response, Schema, SchemaBuilder, Value, dynamic,
};
pub use graphql_constants::{
    GRAPHQL_MODULE_ID, GRAPHQL_MODULE_OPTIONS, RESOLVER_NAME_METADATA, RESOLVER_PROPERTY_METADATA,
    SCALAR_NAME_METADATA,
};
pub use runtime::{
    AbstractGraphQLDriver, DynamicModule, GqlModuleAsyncOptions, GqlModuleOptions,
    GqlOptionsFactory, GraphQLFactory, GraphQLISODateTime, GraphQLModule, GraphQLSchemaHost,
    GraphQLTimestamp, GraphQLTypesLoader, Provider, ProviderKind, extend, generateString,
    normalizeRoutePath,
};
