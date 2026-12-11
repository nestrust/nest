use super::rmq_service_module::RmqServiceModule;

pub const TRANSPORT: &str = "RMQ";
pub const QUEUE: &str = "cats_queue";
pub const RABBITMQ_BROKER_URL_ENV: &str = "RABBITMQ_BROKER_URL";
pub const DEFAULT_BROKER_URL: &str = "amqp://localhost:5672";

pub fn bootstrap() -> RmqServiceModule {
    RmqServiceModule::default()
}
