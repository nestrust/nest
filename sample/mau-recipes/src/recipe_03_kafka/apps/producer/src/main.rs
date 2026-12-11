use super::app_module::AppModule;

pub const CLIENT_ID: &str = "hero";
pub const KAFKA_SERVICE: &str = "KAFKA_SERVICE";
pub const KAFKA_BROKER_URL_1_ENV: &str = "KAFKA_BROKER_URL_1";
pub const KAFKA_BROKER_URL_2_ENV: &str = "KAFKA_BROKER_URL_2";
pub const KAFKA_USERNAME_ENV: &str = "KAFKA_USERNAME";
pub const KAFKA_PASSWORD_ENV: &str = "KAFKA_PASSWORD";
pub const SASL_MECHANISM: &str = "scram-sha-512";
pub const SSL_ENABLED: bool = true;

pub fn bootstrap() -> AppModule {
    AppModule::new()
}
