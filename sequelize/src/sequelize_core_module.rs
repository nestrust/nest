//! Source: `sequelize-upstream/lib/sequelize-core.module.ts`.

use sea_orm::{ConnectOptions, Database, DatabaseConnection};

use crate::common::{
    ConnectionTokenInput, generate_string, get_connection_name, get_connection_token, handle_retry,
};
use crate::entities_metadata_storage::EntitiesMetadataStorage;
use crate::exceptions::{SequelizeError, SequelizeResult};
use crate::interfaces::{
    SequelizeConnectionFactory, SequelizeModuleAsyncOptions, SequelizeModuleOptions,
};
use crate::sequelize_constants::{SEQUELIZE_MODULE_ID, SEQUELIZE_MODULE_OPTIONS};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SequelizeProvider {
    pub provide: String,
    pub use_factory: String,
    pub inject: Vec<String>,
    pub target_model: Option<String>,
}

impl SequelizeProvider {
    pub fn value(provide: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            provide: provide.into(),
            use_factory: value.into(),
            inject: Vec::new(),
            target_model: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SequelizeDynamicModule {
    pub module: String,
    pub imports: Vec<String>,
    pub providers: Vec<SequelizeProvider>,
    pub exports: Vec<String>,
    pub global: bool,
}

impl SequelizeDynamicModule {
    pub fn new(module: impl Into<String>) -> Self {
        Self {
            module: module.into(),
            imports: Vec::new(),
            providers: Vec::new(),
            exports: Vec::new(),
            global: false,
        }
    }
}

pub struct SequelizeCoreModule {
    options: SequelizeModuleOptions,
    connection: Option<DatabaseConnection>,
}

impl SequelizeCoreModule {
    pub fn new(options: SequelizeModuleOptions) -> Self {
        Self {
            options,
            connection: None,
        }
    }

    pub async fn initialize(&mut self) -> SequelizeResult<&DatabaseConnection> {
        if self.connection.is_none() {
            let connection = Self::create_connection_factory(self.options.clone(), None).await?;
            self.connection = Some(connection);
        }
        Ok(self
            .connection
            .as_ref()
            .expect("connection should be initialized"))
    }

    pub fn connection(&self) -> Option<&DatabaseConnection> {
        self.connection.as_ref()
    }

    pub fn is_initialized(&self) -> bool {
        self.connection.is_some()
    }

    pub fn for_root(options: SequelizeModuleOptions) -> SequelizeResult<SequelizeDynamicModule> {
        let connection_provider = Self::create_connection_provider(&options);
        Ok(SequelizeDynamicModule {
            module: "SequelizeCoreModule".to_string(),
            imports: Vec::new(),
            providers: vec![
                connection_provider.clone(),
                SequelizeProvider::value(SEQUELIZE_MODULE_OPTIONS, "options"),
            ],
            exports: vec![connection_provider.provide],
            global: true,
        })
    }

    pub fn for_root_async(
        options: SequelizeModuleAsyncOptions,
    ) -> SequelizeResult<SequelizeDynamicModule> {
        let probe_options = SequelizeModuleOptions {
            name: options.name.clone(),
            ..SequelizeModuleOptions::default()
        };
        let connection_provider = Self::create_connection_provider(&probe_options);
        let mut providers = Self::create_async_providers(&options);
        providers.extend([
            connection_provider.clone(),
            SequelizeProvider::value(SEQUELIZE_MODULE_ID, generate_string()),
        ]);
        providers.extend(options.extra_providers.clone());
        Ok(SequelizeDynamicModule {
            module: "SequelizeCoreModule".to_string(),
            imports: options.imports.clone(),
            providers,
            exports: vec![connection_provider.provide],
            global: true,
        })
    }

    pub async fn on_application_shutdown(&mut self) -> SequelizeResult<()> {
        if !self.options.auto_close_connection {
            return Ok(());
        }
        if let Some(connection) = self.connection.take() {
            connection.close().await.map_err(SequelizeError::from)?;
        }
        Ok(())
    }

    pub fn create_async_providers(options: &SequelizeModuleAsyncOptions) -> Vec<SequelizeProvider> {
        let mut providers = vec![Self::create_async_options_provider(options)];
        if options.use_factory.is_none()
            && options.use_existing.is_none()
            && let Some(use_class) = &options.use_class
        {
            providers.push(SequelizeProvider::value(use_class, "useClass"));
        }
        providers
    }

    pub fn create_async_options_provider(
        options: &SequelizeModuleAsyncOptions,
    ) -> SequelizeProvider {
        if options.use_factory.is_some() {
            return SequelizeProvider {
                provide: SEQUELIZE_MODULE_OPTIONS.to_string(),
                use_factory: "useFactory".to_string(),
                inject: options.inject.clone(),
                target_model: None,
            };
        }
        let inject = options
            .use_class
            .clone()
            .or_else(|| options.use_existing.clone())
            .into_iter()
            .collect();
        SequelizeProvider {
            provide: SEQUELIZE_MODULE_OPTIONS.to_string(),
            use_factory: "createSequelizeOptions".to_string(),
            inject,
            target_model: None,
        }
    }

    pub fn create_connection_provider(options: &SequelizeModuleOptions) -> SequelizeProvider {
        SequelizeProvider {
            provide: get_connection_token(ConnectionTokenInput::Options(options)),
            use_factory: "ConnectionFactory".to_string(),
            inject: Vec::new(),
            target_model: None,
        }
    }

    pub async fn create_connection_factory(
        options: SequelizeModuleOptions,
        connection_factory: Option<SequelizeConnectionFactory>,
    ) -> SequelizeResult<DatabaseConnection> {
        let connection_name = get_connection_name(&options);
        handle_retry(
            options.retry_attempts,
            options.retry_delay_ms,
            &connection_name.clone(),
            options.verbose_retry_log,
            || {
                let options = options.clone();
                let connection_factory = connection_factory.clone();
                let connection_name = connection_name.clone();
                async move {
                    let connect_options = build_connect_options(&options)?;
                    if options.auto_load_models {
                        let _ = EntitiesMetadataStorage::get_entities_by_connection(
                            connection_name.clone(),
                        );
                    }
                    if options.synchronize {
                        // Sequelize's `sync()` has no safe 1:1 SeaORM equivalent; migrations are
                        // the Rust-side replacement. The flag is retained for option parity.
                    }
                    match connection_factory {
                        Some(factory) => {
                            factory(connect_options).await.map_err(SequelizeError::from)
                        }
                        None => Database::connect(connect_options)
                            .await
                            .map_err(SequelizeError::from),
                    }
                }
            },
            options.to_retry.clone().map(|to_retry| {
                move |error: &SequelizeError| match error {
                    SequelizeError::Connection(error) => to_retry(error),
                    _ => true,
                }
            }),
        )
        .await
    }
}

fn build_connect_options(options: &SequelizeModuleOptions) -> SequelizeResult<ConnectOptions> {
    if let Some(connect_options) = &options.connect_options {
        return Ok(connect_options.clone());
    }
    let uri = options.uri.clone().ok_or_else(|| {
        SequelizeError::Message(
            "SequelizeModuleOptions requires either uri or connect_options".to_string(),
        )
    })?;
    Ok(ConnectOptions::new(uri))
}
