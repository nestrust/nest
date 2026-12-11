//! Core exception-filter behavior ported from upstream NestJS.

pub mod base_exception_filter;
pub mod base_exception_filter_context;
pub mod exceptions_handler;
pub mod external_exception_filter;
pub mod external_exception_filter_context;
pub mod external_exceptions_handler;

pub use base_exception_filter::{
    ArgumentsHost, BaseExceptionFilter, DependencyToken, Exception, ExceptionObject,
    ExceptionResponse, ExceptionResponseBody, INVALID_EXCEPTION_FILTER,
    INVALID_MIDDLEWARE_CONFIGURATION, InjectorDependencyContext, InvalidClassModuleKind,
    MICROSERVICES_PACKAGE_NOT_FOUND_EXCEPTION, ModuleRefContext, ReceivedValue, RuntimeException,
    RuntimeExceptionKind, UNHANDLED_RUNTIME_EXCEPTION, UNKNOWN_EXCEPTION_MESSAGE,
    invalid_class_message, invalid_class_scope_message, invalid_middleware_message,
    invalid_module_message, undefined_forwardref_message, undefined_module_message,
    unknown_dependencies_message, unknown_export_message, unknown_request_mapping_message,
    using_invalid_class_as_a_module_message,
};
pub use base_exception_filter_context::BaseExceptionFilterContext;
pub use exceptions_handler::{
    ExceptionFilter, ExceptionFilterMetadata, ExceptionsHandler, select_exception_filter_metadata,
};
pub use external_exception_filter::ExternalExceptionFilter;
pub use external_exception_filter_context::ExternalExceptionFilterContext;
pub use external_exceptions_handler::{
    ExternalExceptionFilterFn, ExternalExceptionFilterMetadata, ExternalExceptionsHandler,
};
