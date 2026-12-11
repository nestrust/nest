//! REPL support ported from Nest's core REPL helpers and native functions.

pub mod assign_to_object_util;
pub mod constants;
pub mod native_functions;
pub mod repl;
pub mod repl_context;
pub mod repl_function;
pub mod repl_interfaces;
pub mod repl_logger;
pub mod repl_native_commands;

pub use assign_to_object_util::{ReplObject, ReplPropertyDescriptor, ReplValue, assign_to_object};
pub use constants::{
    NEST_APPLICATION_LOG_CONTEXT, REPL_DEFAULT_PROMPT, REPL_INITIALIZED_MESSAGE,
    ROUTER_EXPLORER_LOG_CONTEXT, ROUTES_RESOLVER_LOG_CONTEXT,
};
pub use native_functions::{
    DebugReplFn, GetReplFn, HelpReplFn, MethodsReplFn, ResolveReplFn, SelectReplFn,
};
pub use repl::{ReplOptions, ReplServer, repl};
pub(crate) use repl_context::write_collection;
pub use repl_context::{
    DebugToken, ModuleDebugEntry, ReplContext, ReplLookupError, ReplLookupResult,
};
pub use repl_function::{
    ReplFnDefinition, ReplFunction, ReplFunctionClass, native_function_definitions,
};
pub use repl_logger::ReplLogger;
pub use repl_native_commands::{ReplCommand, define_default_commands_on_repl};
