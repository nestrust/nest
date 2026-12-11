use super::consumer_module::ConsumerModule;

pub const GROUP_ID: &str = "hero-consumer";
pub const KAFKA_BROKER_URL_1_ENV: &str = "KAFKA_BROKER_URL_1";
pub const KAFKA_BROKER_URL_2_ENV: &str = "KAFKA_BROKER_URL_2";
pub const KAFKA_USERNAME_ENV: &str = "KAFKA_USERNAME";
pub const KAFKA_PASSWORD_ENV: &str = "KAFKA_PASSWORD";
pub const SASL_MECHANISM: &str = "scram-sha-512";
pub const SSL_ENABLED: bool = true;

pub fn bootstrap() -> ConsumerModule {
    ConsumerModule::default()
}
