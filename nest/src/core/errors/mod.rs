//! Errors ported from upstream `packages/core/errors`.

pub mod exception_handler;
pub mod exceptions;
pub mod exceptions_zone;
pub mod messages;

pub use exception_handler::ExceptionHandler;
pub use exceptions::{
    CircularDependencyException, InvalidClassException, InvalidClassModuleException,
    InvalidClassScopeException, InvalidExceptionFilterException,
    InvalidMiddlewareConfigurationException, InvalidMiddlewareException, InvalidModuleException,
    RuntimeException, UndefinedDependencyException, UndefinedForwardRefException,
    UndefinedModuleException, UnknownDependenciesException, UnknownElementException,
    UnknownExportException, UnknownModuleException, UnknownRequestMappingException,
};
pub use exceptions_zone::{ExceptionsZone, ExceptionsZoneOutcome};
