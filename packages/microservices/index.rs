#![forbid(unsafe_code)]
#![allow(non_snake_case)]
pub use client::client_proxy_factory::{ClientOptions, ClientProxyFactory};
pub use nest_core::{NativeMicroservice as NestMicroservice, NativeTransport};
pub use server::server_factory::{MicroserviceOptions, ServerFactory};
#[cfg(feature = "grpc")]
pub use {
    client::client_grpc::ClientGrpc, interfaces::grpc_options::GrpcOptions,
    server::server_grpc::ServerGrpc,
};
#[cfg(feature = "kafka")]
pub use {
    client::client_kafka::ClientKafka, interfaces::kafka_options::KafkaOptions,
    server::server_kafka::ServerKafka,
};
#[cfg(feature = "mqtt")]
pub use {
    client::client_mqtt::ClientMqtt, interfaces::mqtt_options::MqttOptions,
    server::server_mqtt::ServerMqtt,
};
#[cfg(feature = "nats")]
pub use {
    client::client_nats::ClientNats, interfaces::nats_options::NatsOptions,
    server::server_nats::ServerNats,
};
#[cfg(feature = "rmq")]
pub use {
    client::client_rmq::ClientRMQ, interfaces::rmq_options::RmqOptions,
    server::server_rmq::ServerRMQ,
};
#[path = "client/index.rs"]
pub mod client;
#[path = "ctx-host/index.rs"]
pub mod ctx_host;
#[path = "enums/index.rs"]
pub mod enums;
#[path = "exceptions/index.rs"]
pub mod exceptions;
#[path = "helpers/index.rs"]
pub mod helpers;
#[path = "interfaces/index.rs"]
pub mod interfaces;
#[path = "server/index.rs"]
pub mod server;
pub use client::{ClientProxy, ClientTCP, ClientTcpOptions, ResponseStream};
pub use ctx_host::{RpcContext, TcpContext};
pub use enums::Transport;
pub use exceptions::RpcException;
pub use helpers::{JsonSocketOptions, transformPatternToRoute};
pub use interfaces::{
    IncomingRequest, IncomingResponse, OutgoingEvent, OutgoingRequest, OutgoingResponse,
    PacketMetadata, ReadPacket, WritePacket,
};
pub use server::{MessageHandler, RpcResult, RpcStream, Server, ServerTCP, TcpOptions};
#[cfg(feature = "redis")]
pub use {
    client::client_redis::ClientRedis, interfaces::redis_options::RedisOptions,
    server::server_redis::ServerRedis,
};
