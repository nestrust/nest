//! Port map for upstream `src/throttler.module.ts`.

use crate::interfaces::ThrottlerModuleOptions;
use crate::throttler_constants::THROTTLER_OPTIONS;
use crate::throttler_providers::{ThrottlerStorageProvider, createThrottlerProviders};

#[derive(Debug, Clone, Default)]
pub struct ThrottlerAsyncOptions {
    pub imports: Vec<String>,
    pub useExisting: Option<String>,
    pub useClass: Option<String>,
    pub useFactory: bool,
    pub inject: Vec<String>,
    pub options: ThrottlerModuleOptions,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProviderKind {
    Class,
    Value,
    Factory,
    Storage,
}

#[derive(Debug, Clone)]
pub struct Provider {
    pub provide: String,
    pub kind: ProviderKind,
    pub useValue: Option<ThrottlerModuleOptions>,
    pub inject: Vec<String>,
}

impl Provider {
    pub fn class(provide: impl Into<String>) -> Self {
        Self {
            provide: provide.into(),
            kind: ProviderKind::Class,
            useValue: None,
            inject: Vec::new(),
        }
    }

    pub fn value(provide: impl Into<String>, value: ThrottlerModuleOptions) -> Self {
        Self {
            provide: provide.into(),
            kind: ProviderKind::Value,
            useValue: Some(value),
            inject: Vec::new(),
        }
    }

    pub fn factory(
        provide: impl Into<String>,
        value: ThrottlerModuleOptions,
        inject: Vec<String>,
    ) -> Self {
        Self {
            provide: provide.into(),
            kind: ProviderKind::Factory,
            useValue: Some(value),
            inject,
        }
    }

    pub fn storage() -> Self {
        Self {
            provide: ThrottlerStorageProvider.provide.to_string(),
            kind: ProviderKind::Storage,
            useValue: None,
            inject: vec![THROTTLER_OPTIONS.to_string()],
        }
    }
}

#[derive(Debug, Clone)]
pub struct DynamicModule {
    pub module: String,
    pub global: bool,
    pub imports: Vec<String>,
    pub providers: Vec<Provider>,
    pub exports: Vec<String>,
}

pub struct ThrottlerModule;

impl ThrottlerModule {
    pub fn forRoot(options: ThrottlerModuleOptions) -> DynamicModule {
        let mut providers = createThrottlerProviders(options);
        providers.push(Provider::storage());
        DynamicModule {
            module: "ThrottlerModule".to_string(),
            global: true,
            imports: Vec::new(),
            exports: providers
                .iter()
                .map(|provider| provider.provide.clone())
                .collect(),
            providers,
        }
    }

    pub fn forRootAsync(options: ThrottlerAsyncOptions) -> DynamicModule {
        let mut providers = Self::createAsyncProviders(options.clone());
        providers.push(Provider::storage());
        DynamicModule {
            module: "ThrottlerModule".to_string(),
            global: true,
            imports: options.imports,
            exports: providers
                .iter()
                .map(|provider| provider.provide.clone())
                .collect(),
            providers,
        }
    }

    fn createAsyncProviders(options: ThrottlerAsyncOptions) -> Vec<Provider> {
        if options.useExisting.is_some() || options.useFactory {
            return vec![Self::createAsyncOptionsProvider(options)];
        }
        let use_class = options.useClass.clone().unwrap_or_default();
        vec![
            Self::createAsyncOptionsProvider(options),
            Provider::class(use_class),
        ]
    }

    fn createAsyncOptionsProvider(options: ThrottlerAsyncOptions) -> Provider {
        if options.useFactory {
            return Provider::factory(THROTTLER_OPTIONS, options.options, options.inject);
        }
        Provider::factory(
            THROTTLER_OPTIONS,
            options.options,
            vec![options.useExisting.or(options.useClass).unwrap_or_default()],
        )
    }
}
