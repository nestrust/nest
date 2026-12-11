//! Port map for upstream `lib/jwt.module.ts`.

use crate::interfaces::{JwtModuleAsyncOptions, JwtModuleOptions};
use crate::jwt_constants::JWT_MODULE_OPTIONS;
use crate::jwt_providers::createJwtProvider;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProviderKind {
    Class,
    Value,
    Factory,
}

#[derive(Debug, Clone)]
pub struct Provider {
    pub provide: String,
    pub kind: ProviderKind,
    pub use_value: Option<JwtModuleOptions>,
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

    pub fn value(provide: impl Into<String>, value: JwtModuleOptions) -> Self {
        Self {
            provide: provide.into(),
            kind: ProviderKind::Value,
            use_value: Some(value),
            inject: Vec::new(),
        }
    }

    pub fn factory(
        provide: impl Into<String>,
        value: JwtModuleOptions,
        inject: Vec<String>,
    ) -> Self {
        Self {
            provide: provide.into(),
            kind: ProviderKind::Factory,
            use_value: Some(value),
            inject,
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

impl DynamicModule {
    pub fn jwt_options(&self) -> Option<&JwtModuleOptions> {
        self.providers
            .iter()
            .find(|provider| provider.provide == JWT_MODULE_OPTIONS)
            .and_then(|provider| provider.use_value.as_ref())
    }
}

pub struct JwtModule;

impl JwtModule {
    pub fn register(options: JwtModuleOptions) -> DynamicModule {
        DynamicModule {
            module: "JwtModule".to_string(),
            global: options.global,
            imports: Vec::new(),
            providers: createJwtProvider(options),
            exports: vec!["JwtService".to_string()],
        }
    }

    pub fn registerAsync(options: JwtModuleAsyncOptions) -> DynamicModule {
        DynamicModule {
            module: "JwtModule".to_string(),
            global: options.global,
            imports: options.imports.clone(),
            providers: {
                let mut providers = Self::createAsyncProviders(options.clone());
                providers.extend(options.extra_providers.into_iter().map(Provider::class));
                providers
            },
            exports: vec!["JwtService".to_string()],
        }
    }

    fn createAsyncProviders(options: JwtModuleAsyncOptions) -> Vec<Provider> {
        if options.use_existing.is_some() || options.use_factory {
            return vec![Self::createAsyncOptionsProvider(options)];
        }

        let use_class = options.use_class.clone().unwrap_or_default();
        vec![
            Self::createAsyncOptionsProvider(options),
            Provider::class(use_class),
        ]
    }

    fn createAsyncOptionsProvider(options: JwtModuleAsyncOptions) -> Provider {
        Provider::factory(
            JWT_MODULE_OPTIONS,
            options.options.unwrap_or_default(),
            if options.use_factory {
                options.inject
            } else {
                vec![
                    options
                        .use_existing
                        .or(options.use_class)
                        .unwrap_or_default(),
                ]
            },
        )
    }
}
