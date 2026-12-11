use super::{app_controller::AppController, app_service::AppService};

pub const TCP_SERVICE_HOST_ENV: &str = "TCP_SERVICE_HOST";
pub const TCP_SERVICE_DEFAULT_HOST: &str = "localhost";
pub const TCP_SERVICE_PORT: u16 = 3001;
pub const REDIS_DB_HOST_ENV: &str = "REDIS_DB_HOST";
pub const REDIS_DB_DEFAULT_HOST: &str = "localhost";
pub const REDIS_DB_PORT: u16 = 6379;
pub const REDIS_DB_USERNAME: &str = "default";
pub const REDIS_DB_TOKEN_ENV: &str = "REDIS_DB_TOKEN";
pub const RABBITMQ_BROKER_URL_ENV: &str = "RABBITMQ_BROKER_URL";
pub const RABBITMQ_BROKER_DEFAULT_URL: &str = "amqp://localhost:5672";
pub const NATS_BROKER_URL_ENV: &str = "NATS_BROKER_URL";
pub const NATS_BROKER_DEFAULT_URL: &str = "nats://localhost:4222";

#[derive(Debug, Clone)]
pub struct AppModule {
    pub app_controller: AppController,
}

impl Default for AppModule {
    fn default() -> Self {
        Self {
            app_controller: AppController::new(AppService::default()),
        }
    }
}
