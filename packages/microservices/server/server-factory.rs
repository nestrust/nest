use crate::{Server, ServerTCP, TcpOptions};
use nest_core::NativeTransport;
use std::sync::Arc;

pub enum MicroserviceOptions {
    Tcp(TcpOptions),
    #[cfg(feature = "redis")]
    Redis(crate::RedisOptions),
    #[cfg(feature = "nats")]
    Nats(crate::NatsOptions),
    #[cfg(feature = "mqtt")]
    Mqtt(crate::MqttOptions),
    #[cfg(feature = "rmq")]
    Rmq(crate::RmqOptions),
    #[cfg(feature = "kafka")]
    Kafka(crate::KafkaOptions),
    #[cfg(feature = "grpc")]
    Grpc {
        routes: tonic::service::Routes,
        options: crate::GrpcOptions,
    },
}

pub struct ServerFactory;
impl ServerFactory {
    pub fn create(registry: Arc<Server>, options: MicroserviceOptions) -> Arc<dyn NativeTransport> {
        match options {
            MicroserviceOptions::Tcp(options) => Arc::new(ServerTCP::withServer(options, registry)),
            #[cfg(feature = "redis")]
            MicroserviceOptions::Redis(options) => {
                Arc::new(crate::ServerRedis::new(registry, options))
            }
            #[cfg(feature = "nats")]
            MicroserviceOptions::Nats(options) => {
                Arc::new(crate::ServerNats::new(registry, options))
            }
            #[cfg(feature = "mqtt")]
            MicroserviceOptions::Mqtt(options) => {
                Arc::new(crate::ServerMqtt::new(registry, options))
            }
            #[cfg(feature = "rmq")]
            MicroserviceOptions::Rmq(options) => Arc::new(crate::ServerRMQ::new(registry, options)),
            #[cfg(feature = "kafka")]
            MicroserviceOptions::Kafka(options) => {
                Arc::new(crate::ServerKafka::new(registry, options))
            }
            #[cfg(feature = "grpc")]
            MicroserviceOptions::Grpc { routes, options } => {
                Arc::new(crate::ServerGrpc::new(routes, options))
            }
        }
    }
}
