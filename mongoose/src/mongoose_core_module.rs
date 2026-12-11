//! Port map for upstream `lib/mongoose-core.module.ts`.

use std::time::Duration;

use mongodb::{Client, Database, options::ClientOptions};
use serde::{Deserialize, Serialize};

use crate::{
    common::{getConnectionToken, handleRetry},
    interfaces::{MongooseModuleAsyncOptions, MongooseModuleFactoryOptions, MongooseModuleOptions},
    mongoose_constants::{MONGOOSE_CONNECTION_NAME, MONGOOSE_MODULE_OPTIONS},
    mongoose_providers::{Provider, ProviderKind},
};

pub type MongooseError = mongodb::error::Error;

#[derive(Debug, Clone)]
pub struct MongooseConnection {
    pub name: String,
    pub uri: String,
    pub client: Option<Client>,
}

impl MongooseConnection {
    pub fn database(&self, name: &str) -> Option<Database> {
        self.client.as_ref().map(|client| client.database(name))
    }

    pub async fn close(self) {
        drop(self);
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CoreDynamicModule {
    pub module: String,
    pub imports: Vec<String>,
    pub providers: Vec<Provider>,
    pub exports: Vec<Provider>,
}

pub struct MongooseCoreModule;

impl MongooseCoreModule {
    pub fn forRoot(options: MongooseModuleOptions) -> CoreDynamicModule {
        let mongooseConnectionName = getConnectionToken(options.connectionName.as_deref());
        let connectionProvider = Provider {
            provide: mongooseConnectionName.clone(),
            kind: ProviderKind::Factory,
            inject: Vec::new(),
            model_name: None,
            collection: None,
            discriminator_value: None,
        };
        let mongooseConnectionNameProvider = Provider {
            provide: MONGOOSE_CONNECTION_NAME.to_string(),
            kind: ProviderKind::Value,
            inject: Vec::new(),
            model_name: Some(mongooseConnectionName),
            collection: None,
            discriminator_value: None,
        };
        CoreDynamicModule {
            module: "MongooseCoreModule".to_string(),
            imports: Vec::new(),
            providers: vec![connectionProvider.clone(), mongooseConnectionNameProvider],
            exports: vec![connectionProvider],
        }
    }

    pub fn for_root(options: MongooseModuleOptions) -> CoreDynamicModule {
        Self::forRoot(options)
    }

    pub fn forRootAsync(options: MongooseModuleAsyncOptions) -> CoreDynamicModule {
        let mongooseConnectionName = getConnectionToken(options.connectionName.as_deref());
        let connectionProvider = Provider {
            provide: mongooseConnectionName.clone(),
            kind: ProviderKind::Factory,
            inject: vec![MONGOOSE_MODULE_OPTIONS.to_string()],
            model_name: None,
            collection: None,
            discriminator_value: None,
        };
        let mongooseConnectionNameProvider = Provider {
            provide: MONGOOSE_CONNECTION_NAME.to_string(),
            kind: ProviderKind::Value,
            inject: Vec::new(),
            model_name: Some(mongooseConnectionName),
            collection: None,
            discriminator_value: None,
        };
        let mut providers = Self::createAsyncProviders(options.clone());
        providers.push(connectionProvider.clone());
        providers.push(mongooseConnectionNameProvider);
        CoreDynamicModule {
            module: "MongooseCoreModule".to_string(),
            imports: options.imports,
            providers,
            exports: vec![connectionProvider],
        }
    }

    pub fn for_root_async(options: MongooseModuleAsyncOptions) -> CoreDynamicModule {
        Self::forRootAsync(options)
    }

    pub fn createAsyncProviders(options: MongooseModuleAsyncOptions) -> Vec<Provider> {
        if options.useExisting.is_some() || options.useFactory {
            return vec![Self::createAsyncOptionsProvider(options)];
        }
        let use_class = options.useClass.clone().unwrap_or_default();
        vec![
            Self::createAsyncOptionsProvider(options),
            Provider {
                provide: use_class,
                kind: ProviderKind::Class,
                inject: Vec::new(),
                model_name: None,
                collection: None,
                discriminator_value: None,
            },
        ]
    }

    pub fn createAsyncOptionsProvider(options: MongooseModuleAsyncOptions) -> Provider {
        let inject = if options.useFactory {
            options.inject
        } else {
            vec![options.useClass.or(options.useExisting).unwrap_or_default()]
        };
        Provider {
            provide: MONGOOSE_MODULE_OPTIONS.to_string(),
            kind: ProviderKind::Factory,
            inject,
            model_name: None,
            collection: None,
            discriminator_value: None,
        }
    }

    pub async fn createMongooseConnection(
        uri: impl Into<String>,
        mongooseOptions: MongooseModuleFactoryOptions,
    ) -> Result<MongooseConnection, MongooseError> {
        let uri = uri.into();
        let name = getConnectionToken(mongooseOptions.connectionName.as_deref());
        if mongooseOptions.lazyConnection.unwrap_or(false) {
            return Ok(MongooseConnection {
                name,
                uri,
                client: None,
            });
        }
        let client_options = match mongooseOptions.clientOptions {
            Some(options) => options,
            None => ClientOptions::parse(&uri).await?,
        };
        let retry_attempts = mongooseOptions.retryAttempts.unwrap_or(9);
        let retry_delay = mongooseOptions
            .retryDelay
            .unwrap_or(Duration::from_millis(3000));
        let verbose = mongooseOptions.verboseRetryLog.unwrap_or(false);
        let client = handleRetry(retry_attempts, retry_delay, verbose, || async {
            Client::with_options(client_options.clone())
        })
        .await
        .map_err(|error| error.source)?;
        Ok(MongooseConnection {
            name,
            uri,
            client: Some(client),
        })
    }

    pub async fn onApplicationShutdown(connection: Option<MongooseConnection>) {
        if let Some(connection) = connection {
            connection.close().await;
        }
    }
}
