//! External package type mirrors from upstream `packages/microservices/external`.

pub mod grpc_options_interface;
pub mod kafka_interface;
pub mod mqtt_options_interface;
pub mod nats_codec_interface;
pub mod redis_interface;
pub mod rmq_url_interface;

pub use grpc_options_interface::GrpcOptions;
pub use kafka_interface::*;
pub use mqtt_options_interface::*;
pub use nats_codec_interface::NatsCodec;
pub use redis_interface::IORedisOptions;
pub use rmq_url_interface::*;
