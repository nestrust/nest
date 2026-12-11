//! Port map for upstream `lib/http.module.ts`.

use crate::http_constants::{AXIOS_INSTANCE_TOKEN, HTTP_MODULE_ID, HTTP_MODULE_OPTIONS};
use crate::interfaces::{HttpModuleAsyncOptions, HttpModuleOptions};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProviderKind {
    Class,
    Value,
    Factory,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Provider {
    pub provide: String,
    pub kind: ProviderKind,
    pub use_value: Option<serde_json::Value>,
    pub inject: Vec<String>,
}

impl Provider {
    pub fn class(provide: impl Into<String>) -> Self {
        Self {
            provide: provide.into(),
            kind: ProviderKind::Class,
            use_value: None,
            inject: Vec::new(),
        }
    }

    pub fn value<T: Serialize>(provide: impl Into<String>, value: T) -> Self {
        Self {
            provide: provide.into(),
            kind: ProviderKind::Value,
            use_value: serde_json::to_value(value).ok(),
            inject: Vec::new(),
        }
    }

    pub fn factory(provide: impl Into<String>, inject: Vec<String>) -> Self {
        Self {
            provide: provide.into(),
            kind: ProviderKind::Factory,
            use_value: None,
            inject,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DynamicModule {
    pub global: bool,
    pub module: String,
    pub imports: Vec<String>,
    pub providers: Vec<Provider>,
    pub exports: Vec<String>,
}

impl DynamicModule {
    pub fn http_options(&self) -> Option<HttpModuleOptions> {
        self.providers
            .iter()
            .find(|provider| provider.provide == HTTP_MODULE_OPTIONS)
            .and_then(|provider| provider.use_value.as_ref())
            .and_then(|value| serde_json::from_value(value.clone()).ok())
    }
}

pub struct HttpModule;

impl HttpModule {
    pub fn register(config: HttpModuleOptions) -> DynamicModule {
        DynamicModule {
            global: config.global,
            module: "HttpModule".to_string(),
            imports: Vec::new(),
            providers: vec![
                Provider::value(AXIOS_INSTANCE_TOKEN, &config.axios),
                Provider::value(HTTP_MODULE_ID, uuid::Uuid::new_v4().to_string()),
            ],
            exports: Vec::new(),
        }
    }

    pub fn registerAsync(options: HttpModuleAsyncOptions) -> DynamicModule {
        let mut providers = Self::createAsyncProviders(options.clone());
        providers.push(Provider::factory(
            AXIOS_INSTANCE_TOKEN,
            vec![HTTP_MODULE_OPTIONS.to_string()],
        ));
        providers.push(Provider::value(
            HTTP_MODULE_ID,
            uuid::Uuid::new_v4().to_string(),
        ));
        providers.extend(
            options
                .extraProviders
                .iter()
                .map(|provider| Provider::class(provider.clone())),
        );

        DynamicModule {
            global: options.global,
            module: "HttpModule".to_string(),
            imports: options.imports,
            providers,
            exports: Vec::new(),
        }
    }

    pub fn register_async(options: HttpModuleAsyncOptions) -> DynamicModule {
        Self::registerAsync(options)
    }

    fn createAsyncProviders(options: HttpModuleAsyncOptions) -> Vec<Provider> {
        if options.use_existing.is_some() || options.use_factory.is_some() {
            return vec![Self::createAsyncOptionsProvider(options)];
        }

        let use_class = options.use_class.clone().unwrap_or_default();
        vec![
            Self::createAsyncOptionsProvider(options),
            Provider::class(use_class),
        ]
    }

    fn createAsyncOptionsProvider(options: HttpModuleAsyncOptions) -> Provider {
        if options.use_factory.is_some() {
            return Provider::factory(HTTP_MODULE_OPTIONS, options.inject);
        }

        Provider::factory(
            HTTP_MODULE_OPTIONS,
            vec![options.use_existing.unwrap_or_else(|| {
                options
                    .use_class
                    .expect("registerAsync requires useExisting, useClass, or useFactory")
            })],
        )
    }
}
