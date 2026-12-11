#[path = "server.rs"]
mod server_base;
#[path = "server-tcp.rs"]
pub mod server_tcp;
pub use server_base::{MessageHandler, RpcResult, RpcStream, Server};
pub use server_tcp::{ServerTCP, TcpOptions};
#[path = "server-factory.rs"]
pub mod server_factory;
#[cfg(feature = "grpc")]
#[path = "server-grpc.rs"]
pub mod server_grpc;
#[cfg(feature = "kafka")]
#[path = "server-kafka.rs"]
pub mod server_kafka;
#[cfg(feature = "mqtt")]
#[path = "server-mqtt.rs"]
pub mod server_mqtt;
#[cfg(feature = "nats")]
#[path = "server-nats.rs"]
pub mod server_nats;
#[cfg(feature = "redis")]
#[path = "server-redis.rs"]
pub mod server_redis;
#[cfg(feature = "rmq")]
#[path = "server-rmq.rs"]
pub mod server_rmq;
