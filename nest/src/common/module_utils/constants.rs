//! Constants for configurable module utilities.

pub const DEFAULT_METHOD_KEY: &str = "register";
pub const DEFAULT_FACTORY_CLASS_METHOD_KEY: &str = "create";
pub const ASYNC_METHOD_SUFFIX: &str = "Async";
pub const CONFIGURABLE_MODULE_ID: &str = "CONFIGURABLE_MODULE_ID";
pub const ASYNC_OPTIONS_METADATA_KEYS: [&str; 6] = [
    "useFactory",
    "useClass",
    "useExisting",
    "inject",
    "imports",
    "provideInjectionTokensFrom",
];
