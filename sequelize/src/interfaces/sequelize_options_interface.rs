//! Source: `sequelize-upstream/lib/interfaces/sequelize-options.interface.ts`.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use sea_orm::{ConnectOptions, DatabaseConnection};

use crate::sequelize_core_module::SequelizeProvider;

pub type SequelizeConnectionFactory = Arc<
    dyn Fn(
            ConnectOptions,
        )
            -> Pin<Box<dyn Future<Output = Result<DatabaseConnection, sea_orm::DbErr>> + Send>>
        + Send
        + Sync,
>;

pub type SequelizeRetryPredicate = Arc<dyn Fn(&sea_orm::DbErr) -> bool + Send + Sync>;

pub trait SequelizeOptionsFactory: Send + Sync {
    fn create_sequelize_options(
        &self,
        connection_name: Option<&str>,
    ) -> Pin<Box<dyn Future<Output = SequelizeModuleOptions> + Send + '_>>;
}

#[derive(Clone)]
pub struct SequelizeModuleOptions {
    pub name: Option<String>,
    pub uri: Option<String>,
    pub connect_options: Option<ConnectOptions>,
    pub retry_attempts: usize,
    pub retry_delay_ms: u64,
    pub auto_load_models: bool,
    pub synchronize: bool,
    pub auto_close_connection: bool,
    pub verbose_retry_log: bool,
    pub to_retry: Option<SequelizeRetryPredicate>,
}

impl Default for SequelizeModuleOptions {
    fn default() -> Self {
        Self {
            name: None,
            uri: None,
            connect_options: None,
            retry_attempts: 9,
            retry_delay_ms: 3000,
            auto_load_models: false,
            synchronize: true,
            auto_close_connection: true,
            verbose_retry_log: false,
            to_retry: None,
        }
    }
}

impl SequelizeModuleOptions {
    pub fn named(name: impl Into<String>) -> Self {
        Self {
            name: Some(name.into()),
            ..Self::default()
        }
    }

    pub fn with_uri(mut self, uri: impl Into<String>) -> Self {
        self.uri = Some(uri.into());
        self
    }

    pub fn with_connect_options(mut self, connect_options: ConnectOptions) -> Self {
        self.connect_options = Some(connect_options);
        self
    }
}

#[derive(Clone, Default)]
pub struct SequelizeModuleAsyncOptions {
    pub name: Option<String>,
    pub imports: Vec<String>,
    pub use_existing: Option<String>,
    pub use_class: Option<String>,
    pub use_factory: Option<Arc<dyn Fn() -> SequelizeModuleOptions + Send + Sync>>,
    pub connection_factory: Option<SequelizeConnectionFactory>,
    pub inject: Vec<String>,
    pub extra_providers: Vec<SequelizeProvider>,
}
