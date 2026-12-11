use crate::{ClientProxy, ClientTCP, ClientTcpOptions, RpcException};
use std::{net::SocketAddr, sync::Arc};

pub enum ClientOptions {
    Tcp {
        address: SocketAddr,
        options: ClientTcpOptions,
    },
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
}

pub struct ClientProxyFactory;
impl ClientProxyFactory {
    pub fn create(options: ClientOptions) -> Result<Arc<dyn ClientProxy>, RpcException> {
        Ok(match options {
            ClientOptions::Tcp { address, options } => Arc::new(ClientTCP::new(address, options)),
            #[cfg(feature = "redis")]
            ClientOptions::Redis(options) => Arc::new(crate::ClientRedis::new(options)?),
            #[cfg(feature = "nats")]
            ClientOptions::Nats(options) => Arc::new(crate::ClientNats::new(options)?),
            #[cfg(feature = "mqtt")]
            ClientOptions::Mqtt(options) => Arc::new(crate::ClientMqtt::new(options)?),
            #[cfg(feature = "rmq")]
            ClientOptions::Rmq(options) => Arc::new(crate::ClientRMQ::new(options)?),
            #[cfg(feature = "kafka")]
            ClientOptions::Kafka(options) => Arc::new(crate::ClientKafka::new(options)?),
        })
    }

    #[cfg(feature = "grpc")]
    pub fn createGrpc(endpoint: tonic::transport::Endpoint) -> crate::ClientGrpc {
        crate::ClientGrpc::new(endpoint)
    }
}
