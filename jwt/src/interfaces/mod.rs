//! Port map for upstream `lib/interfaces/index.ts`.

pub mod jwt_module_options_interface;

pub use jwt_module_options_interface::{
    GetSecretKeyResult, JwtModuleAsyncOptions, JwtModuleOptions, JwtOptionsFactory,
    JwtRuntimeOptions, JwtSecretRequestType, JwtSignOptions, JwtVerifyOptions,
};
