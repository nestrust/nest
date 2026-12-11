//! Source: nestjs-upstream/packages/microservices/server/server-factory.ts.

use super::server::ServerInstance;
use super::server_grpc::GrpcServer;
use super::server_kafka::KafkaServer;
use super::server_mqtt::MqttServer;
use super::server_nats::NatsServer;
use super::server_redis::RedisServer;
use super::server_rmq::RmqServer;
use super::server_tcp::TcpServer;
use crate::microservices::MicroserviceOptions;

pub struct ServerFactory;

impl ServerFactory {
    pub fn create(microservice_options: MicroserviceOptions) -> ServerInstance {
        match microservice_options {
            MicroserviceOptions::Redis(options) => ServerInstance::Redis(RedisServer::new(options)),
            MicroserviceOptions::Nats(options) => ServerInstance::Nats(NatsServer::new(options)),
            MicroserviceOptions::Mqtt(options) => ServerInstance::Mqtt(MqttServer::new(options)),
            MicroserviceOptions::Grpc(options) => ServerInstance::Grpc(GrpcServer::new(options)),
            MicroserviceOptions::Kafka(options) => ServerInstance::Kafka(KafkaServer::new(options)),
            MicroserviceOptions::Rmq(options) => ServerInstance::Rmq(RmqServer::new(options)),
            MicroserviceOptions::Tcp(options) => ServerInstance::Tcp(TcpServer::new(options)),
        }
    }
}
