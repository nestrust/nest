use super::nats_service_module::NatsServiceModule;

pub const TRANSPORT: &str = "NATS";
pub const NATS_BROKER_URL_ENV: &str = "NATS_BROKER_URL";
pub const DEFAULT_BROKER_URL: &str = "nats://localhost:4222";

pub fn bootstrap() -> NatsServiceModule {
    NatsServiceModule::default()
}
