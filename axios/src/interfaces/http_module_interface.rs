//! Port map for upstream `lib/interfaces/http-module.interface.ts`.

use crate::http_service::AxiosRequestConfig;
use serde::{Deserialize, Serialize};
use std::future::Future;
use std::pin::Pin;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct HttpModuleOptions {
    #[serde(flatten)]
    pub axios: AxiosRequestConfig,
    pub global: bool,
}

impl HttpModuleOptions {
    pub fn new(axios: AxiosRequestConfig) -> Self {
        Self {
            axios,
            global: false,
        }
    }

    pub fn global(mut self, global: bool) -> Self {
        self.global = global;
        self
    }
}

pub type HttpModuleOptionsFuture =
    Pin<Box<dyn Future<Output = HttpModuleOptions> + Send + Sync + 'static>>;

pub trait HttpModuleOptionsFactory: Send + Sync {
    fn createHttpOptions(&self) -> HttpModuleOptionsFuture;

    fn create_http_options(&self) -> HttpModuleOptionsFuture {
        self.createHttpOptions()
    }
}

#[derive(Clone)]
pub struct HttpModuleAsyncOptions {
    pub imports: Vec<String>,
    pub use_existing: Option<String>,
    pub use_class: Option<String>,
    pub use_factory: Option<fn() -> HttpModuleOptionsFuture>,
    pub inject: Vec<String>,
    pub extraProviders: Vec<String>,
    pub global: bool,
    pub options: Option<HttpModuleOptions>,
}

impl std::fmt::Debug for HttpModuleAsyncOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HttpModuleAsyncOptions")
            .field("imports", &self.imports)
            .field("use_existing", &self.use_existing)
            .field("use_class", &self.use_class)
            .field("use_factory", &self.use_factory.map(|_| "<factory>"))
            .field("inject", &self.inject)
            .field("extraProviders", &self.extraProviders)
            .field("global", &self.global)
            .field("options", &self.options)
            .finish()
    }
}

impl Default for HttpModuleAsyncOptions {
    fn default() -> Self {
        Self {
            imports: Vec::new(),
            use_existing: None,
            use_class: None,
            use_factory: None,
            inject: Vec::new(),
            extraProviders: Vec::new(),
            global: false,
            options: None,
        }
    }
}
