use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::http::StatusCode;
use axum::{Json, Router};
use cache_manager::{CacheManager, CacheManagerOptions};
use config::{ConfigModule, ConfigModuleOptions, ConfigService};
use event_emitter::{ConstructorOptions, EventEmitter2};
use jwt::JwtService;
use nest::common::decorators::Module;
use nest::core::metadata::{MetadataRegistry, ModuleId, ModuleMetadata};
use sea::{DataSourceNameRegistry, SeaCoreModule, SeaModuleOptions};
use sea_orm::ConnectOptions;
use sea_orm::DatabaseConnection;
use serde_json::{Value, json};
use throttler::{
    ThrottlerGuard, ThrottlerModuleOptions, ThrottlerOptions, ThrottlerStorageService,
};
use tower_http::cors::CorsLayer;

use crate::auth::AuthModule;
use crate::docs::DocsModule;
use crate::health::HealthModule;
use crate::migration::AuthUserMigration;
use crate::smoke::SmokeModule;
use crate::user::UserModule;

const DEFAULT_DATABASE_URL: &str = "postgres://postgres:AnyPassword@localhost:5432/postgres";
const DEFAULT_JWT_SECRET: &str = "nestrs-example-secret";

#[derive(Clone)]
pub struct AppState {
    pub database: Option<DatabaseConnection>,
    pub jwt: JwtService,
    pub cache: CacheManager,
    pub events: EventEmitter2,
    pub throttler: Arc<Mutex<ThrottlerGuard>>,
    pub throttler_storage: Arc<Mutex<ThrottlerStorageService>>,
}

pub struct AppModule {
    state: AppState,
    database_url: String,
}

impl AppModule {
    pub fn metadata() -> ModuleMetadata {
        Module::new()
            .with_import(ModuleId::of::<UserModule>())
            .with_import(ModuleId::of::<AuthModule>())
            .metadata_for(ModuleId::of::<Self>())
    }

    pub fn metadata_registry() -> MetadataRegistry {
        let mut registry = MetadataRegistry::new();
        registry.register_module(Self::metadata());
        UserModule::register_metadata(&mut registry);
        AuthModule::register_metadata(&mut registry);
        registry
    }

    pub async fn bootstrap() -> Self {
        let _metadata_registry = Self::metadata_registry();
        let config = create_config_service();
        let database_url = config_string(&config, "NESTRS_EXAMPLE_DATABASE_URL")
            .unwrap_or_else(|| DEFAULT_DATABASE_URL.to_string());
        let jwt_secret = config_string(&config, "NESTRS_EXAMPLE_JWT_SECRET")
            .unwrap_or_else(|| DEFAULT_JWT_SECRET.to_string());

        let database = DatabaseModule::connect(database_url.clone()).await;
        let auth_module = AuthModule::register(jwt_secret);
        let cache = CacheManager::new(CacheManagerOptions {
            ttl: Some(10_000),
            ..Default::default()
        });
        let events = EventEmitter2::new(ConstructorOptions {
            wildcard: true,
            ..Default::default()
        });
        events.on("auth.*", |_payload| Ok(()));

        let mut throttler =
            ThrottlerGuard::new(ThrottlerModuleOptions::Array(vec![ThrottlerOptions::new(
                20, 60_000,
            )]));
        throttler.onModuleInit();

        Self {
            state: AppState {
                database,
                jwt: auth_module.jwt_service,
                cache,
                events,
                throttler: Arc::new(Mutex::new(throttler)),
                throttler_storage: Arc::new(Mutex::new(ThrottlerStorageService::new())),
            },
            database_url,
        }
    }

    pub fn into_router(self) -> Router {
        Router::new()
            .merge(HealthModule::routes())
            .merge(SmokeModule::routes())
            .merge(DocsModule::routes())
            .merge(AuthModule::routes())
            .merge(UserModule::routes())
            .layer(CorsLayer::permissive())
            .with_state(self.state)
    }

    pub fn database_url(&self) -> &str {
        &self.database_url
    }
}

struct DatabaseModule;

impl DatabaseModule {
    async fn connect(database_url: String) -> Option<DatabaseConnection> {
        DataSourceNameRegistry::clear();
        let mut connect_options = ConnectOptions::new(database_url);
        connect_options
            .connect_timeout(Duration::from_millis(750))
            .acquire_timeout(Duration::from_millis(750));
        let mut options = SeaModuleOptions::named("example").with_connect_options(connect_options);
        options.retry_attempts = 1;
        options.retry_delay_ms = 250;
        let mut module = SeaCoreModule::new(options);
        match module.initialize().await {
            Ok(database) => {
                let database = database.clone();
                if let Err(error) = AuthUserMigration::up(&database).await {
                    eprintln!("auth/user migration failed: {error}");
                    return None;
                }
                Some(database)
            }
            Err(error) => {
                eprintln!("database connection failed, DB routes will return 503: {error}");
                None
            }
        }
    }
}

fn create_config_service() -> ConfigService {
    ConfigModule::create_config_service(&ConfigModuleOptions {
        cache: true,
        ..Default::default()
    })
    .unwrap_or_else(|_| ConfigService::default())
}

fn config_string(config: &ConfigService, key: &str) -> Option<String> {
    let mut config = config.clone();
    config
        .get(key)
        .and_then(|value| value.as_str().map(ToOwned::to_owned))
}

pub fn database(state: &AppState) -> Result<&DatabaseConnection, (StatusCode, Json<Value>)> {
    state
        .database
        .as_ref()
        .ok_or_else(|| http_error(StatusCode::SERVICE_UNAVAILABLE, "database is unavailable"))
}

pub fn http_error(status: StatusCode, message: impl Into<String>) -> (StatusCode, Json<Value>) {
    (status, Json(json!({ "error": message.into() })))
}
