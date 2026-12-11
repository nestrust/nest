//! Common package scaffold.
//!
//! Mirrors the public module shape of upstream `packages/common`.

mod compat;
pub mod constants;
pub mod decorators;
pub mod enums;
pub mod exceptions;
pub mod file_stream;
pub mod interfaces;
pub mod module_utils;
pub mod pipes;
pub mod serializer;
pub mod services;
pub mod utils;

pub use compat::{
    Injectable, InjectableMetadata, InjectableScope, NoopWarningLogger, TypeName, TypeToken,
    WarningLogger,
};
pub use interfaces::{
    BeforeApplicationShutdown, OnApplicationBootstrap, OnApplicationShutdown, OnModuleDestroy,
    OnModuleInit,
};
pub use services::{
    ConsoleLogger, ConsoleLoggerOptions, LOG_LEVELS, LogLevel, Logger, LoggerService,
    ParseLogLevelError, ParseLogLevelsError, filter_log_levels, is_log_level, is_log_level_enabled,
};
