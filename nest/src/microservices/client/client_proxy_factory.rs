//! Source: nestjs-upstream/packages/microservices/client/client-proxy-factory.ts.

use super::client_grpc::GrpcClientProxy;
use super::client_kafka::KafkaClientProxy;
use super::client_mqtt::MqttClientProxy;
use super::client_nats::NatsClientProxy;
use super::client_proxy::{ClientProxyInstance, CustomClientProxy};
use super::client_redis::RedisClientProxy;
use super::client_rmq::RmqClientProxy;
use super::client_tcp::TcpClientProxy;
use crate::microservices::ClientOptions;

pub struct ClientProxyFactory;

impl ClientProxyFactory {
    pub fn create(client_options: ClientOptions) -> ClientProxyInstance {
        match client_options {
            ClientOptions::Tcp(options) => ClientProxyInstance::Tcp(TcpClientProxy::new(options)),
            ClientOptions::Redis(options) => {
                ClientProxyInstance::Redis(RedisClientProxy::new(options))
            }
            ClientOptions::Nats(options) => {
                ClientProxyInstance::Nats(NatsClientProxy::new(options))
            }
            ClientOptions::Mqtt(options) => {
                ClientProxyInstance::Mqtt(MqttClientProxy::new(options))
            }
            ClientOptions::Grpc(options) => {
                ClientProxyInstance::Grpc(GrpcClientProxy::new(options))
            }
            ClientOptions::Rmq(options) => ClientProxyInstance::Rmq(RmqClientProxy::new(options)),
            ClientOptions::Kafka(options) => {
                ClientProxyInstance::Kafka(KafkaClientProxy::new(options))
            }
            ClientOptions::Custom(options) => {
                ClientProxyInstance::Custom(CustomClientProxy::new(options))
            }
        }
    }
}
