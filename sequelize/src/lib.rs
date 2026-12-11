//! Rust port of `@nestjs/sequelize`.
//!
//! Source baseline: `sequelize-upstream` commit
//! `1534748aee96f94d072fa01a80477e496ba91ef8`.
//!
//! Upstream Sequelize relies on TypeScript decorators, runtime reflection, and
//! dynamic model repositories. Rust has no direct 1:1 Sequelize replacement, so
//! this crate preserves the NestJS module/provider/token lifecycle and uses
//! SeaORM as the ORM backend.

pub mod common;
pub mod entities_metadata_storage;
pub mod exceptions;
pub mod interfaces;
pub mod sequelize_constants;
pub mod sequelize_core_module;
pub mod sequelize_module;
pub mod sequelize_providers;

pub use common::{
    ConnectionTokenInput, InjectConnection, InjectModel, generate_string, get_connection_name,
    get_connection_prefix, get_connection_token, get_model_token, handle_retry,
};
pub use entities_metadata_storage::EntitiesMetadataStorage;
pub use exceptions::{CircularDependencyException, SequelizeError, SequelizeResult};
pub use interfaces::{
    ModelClass, SequelizeConnectionFactory, SequelizeModuleAsyncOptions, SequelizeModuleOptions,
    SequelizeOptionsFactory,
};
pub use sequelize_constants::*;
pub use sequelize_core_module::{SequelizeCoreModule, SequelizeDynamicModule, SequelizeProvider};
pub use sequelize_module::SequelizeModule;
pub use sequelize_providers::create_sequelize_providers;
