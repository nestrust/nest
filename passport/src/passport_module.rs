use crate::interfaces::{AuthModuleAsyncOptions, AuthModuleOptions, AuthOptionsFactory};

#[derive(Debug, Clone, PartialEq)]
pub enum ProviderKind {
    Value(AuthModuleOptions),
    Class(String),
    Factory {
        inject: Vec<String>,
        options: AuthModuleOptions,
    },
    FactoryRef {
        inject: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Provider {
    pub provide: String,
    pub kind: ProviderKind,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DynamicModule {
    pub module: String,
    pub imports: Vec<String>,
    pub providers: Vec<Provider>,
    pub exports: Vec<String>,
}

pub struct PassportModule;

impl PassportModule {
    pub fn register(options: AuthModuleOptions) -> DynamicModule {
        DynamicModule {
            module: "PassportModule".to_string(),
            imports: Vec::new(),
            providers: vec![Provider {
                provide: "AuthModuleOptions".to_string(),
                kind: ProviderKind::Value(options),
            }],
            exports: vec!["AuthModuleOptions".to_string()],
        }
    }

    pub fn registerAsync(options: AuthModuleAsyncOptions) -> DynamicModule {
        DynamicModule {
            module: "PassportModule".to_string(),
            imports: options.imports.clone(),
            providers: Self::createAsyncProviders(options),
            exports: vec!["AuthModuleOptions".to_string()],
        }
    }

    pub fn createAsyncProviders(options: AuthModuleAsyncOptions) -> Vec<Provider> {
        if options.useExisting.is_some() || options.useFactory.is_some() {
            return vec![Self::createAsyncOptionsProvider(options)];
        }

        let use_class = options.useClass.clone().unwrap_or_default();
        vec![
            Self::createAsyncOptionsProvider(options),
            Provider {
                provide: use_class.clone(),
                kind: ProviderKind::Class(use_class),
            },
        ]
    }

    pub fn createAsyncOptionsProvider(options: AuthModuleAsyncOptions) -> Provider {
        if let Some(factory) = options.useFactory {
            return Provider {
                provide: "AuthModuleOptions".to_string(),
                kind: ProviderKind::Factory {
                    inject: options.inject.clone(),
                    options: factory(Vec::new()),
                },
            };
        }

        Provider {
            provide: "AuthModuleOptions".to_string(),
            kind: ProviderKind::FactoryRef {
                inject: vec![options.useExisting.or(options.useClass).unwrap_or_default()],
            },
        }
    }

    pub fn createFromFactory(factory: &dyn AuthOptionsFactory) -> AuthModuleOptions {
        factory.createAuthOptions()
    }
}
