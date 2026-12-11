//! Rust port of `@nestjs/mongoose`.
//!
//! Source baseline: `mongoose-upstream` package `@nestjs/mongoose` 11.0.4.
//!
//! Rust does not have a mature drop-in Mongoose replacement with the same NestJS
//! module/provider semantics. This crate keeps the upstream integration surface
//! and delegates database access to the official `mongodb` Rust driver.

#![allow(non_snake_case, non_camel_case_types)]

pub mod common;
pub mod decorators;
pub mod errors;
pub mod factories;
pub mod interfaces;
pub mod metadata;
pub mod mongoose_constants;
pub mod mongoose_core_module;
pub mod mongoose_module;
pub mod mongoose_providers;
pub mod pipes;
pub mod storages;
pub mod utils;

pub use common::{InjectConnection, InjectModel, getConnectionToken, getModelToken, handleRetry};
pub use decorators::{Prop, PropOptions, Schema, SchemaOptions, Virtual, VirtualOptions};
pub use errors::CannotDetermineTypeError;
pub use factories::{DefinitionsFactory, SchemaFactory, VirtualsFactory};
pub use interfaces::{
    AsyncModelFactory, DiscriminatorOptions, ModelDefinition, MongooseModuleAsyncOptions,
    MongooseModuleFactoryOptions, MongooseModuleOptions, MongooseOptionsFactory,
};
pub use metadata::{PropertyMetadata, SchemaMetadata, VirtualMetadataInterface};
pub use mongoose_constants::{
    DEFAULT_DB_CONNECTION, MONGOOSE_CONNECTION_NAME, MONGOOSE_MODULE_OPTIONS, RAW_OBJECT_DEFINITION,
};
pub use mongoose_core_module::{MongooseConnection, MongooseCoreModule, MongooseError};
pub use mongoose_module::MongooseModule;
pub use mongoose_providers::{
    Provider, ProviderKind, createMongooseAsyncProviders, createMongooseProviders,
};
pub use pipes::{IsObjectIdPipe, ParseObjectIdPipe};
pub use storages::{TypeMetadataStorage, TypeMetadataStorageHost};
pub use utils::{isTargetEqual, raw};

pub use mongodb::{
    Client, Collection, Database,
    bson::{self, Bson, Document, doc, oid::ObjectId},
    options::ClientOptions,
};
