//! Rust port of `@nestjs/axios`.
//!
//! Source baseline: `axios-upstream` package `@nestjs/axios` 4.0.1.
//!
//! Upstream NestJS wraps the npm `axios` client and exposes Observable-returning
//! methods through `HttpService`. Rust has no broadly adopted Axios-compatible
//! crate, so this port keeps the same Nest module/service surface while using
//! `reqwest` as the underlying HTTP client.

#![allow(non_snake_case, non_camel_case_types)]

pub mod http_constants;
pub mod http_module;
pub mod http_service;
pub mod interfaces;

pub use http_constants::{AXIOS_INSTANCE_TOKEN, HTTP_MODULE_ID, HTTP_MODULE_OPTIONS};
pub use http_module::{DynamicModule, HttpModule, Provider, ProviderKind};
pub use http_service::{
    AxiosBody, AxiosError, AxiosHeaders, AxiosInstance, AxiosRequestConfig, AxiosResponse,
    AxiosResult, HttpService, ResponseType,
};
pub use interfaces::{HttpModuleAsyncOptions, HttpModuleOptions, HttpModuleOptionsFactory};
