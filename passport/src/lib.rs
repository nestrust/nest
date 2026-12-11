//! Rust port of `@nestjs/passport`.
//!
//! Source baseline: `passport-upstream` package `@nestjs/passport` 11.0.5.
//!
//! The upstream package wraps the npm `passport` runtime. There are Rust crates
//! named similarly, but none provide a framework-neutral, Passport.js-compatible
//! strategy registry with Nest module semantics, so this crate keeps a small
//! internal `passport` shim and maps the Nest-facing API 1:1.

#![allow(non_snake_case, non_camel_case_types)]

pub mod abstract_strategy;
pub mod auth_guard;
pub mod interfaces;
pub mod options;
pub mod passport;
pub mod passport_module;
pub mod utils;

pub use abstract_strategy::AbstractStrategy;
pub use auth_guard::{
    AuthGuard, AuthGuardTemplate, AuthRequest, AuthStrategyType, ExecutionContext, IAuthGuard,
    NO_STRATEGY_ERROR, UnauthorizedException, createAuthGuard, createPassportContext,
};
pub use interfaces::{
    AuthModuleAsyncOptions, AuthModuleOptions, AuthOptionsFactory, IAuthModuleOptions, Type,
    WithoutCallback,
};
pub use options::{DefaultOptions, defaultOptions};
pub use passport::{
    AllConstructorParameters, PassportRegistry, PassportSerializer, PassportStrategy,
    PassportStrategyMixin,
};
pub use passport::{AuthCallback, AuthOutcome, PassportError, Strategy, globalPassport};
pub use passport_module::{DynamicModule, PassportModule, Provider, ProviderKind};
pub use utils::memoize;
