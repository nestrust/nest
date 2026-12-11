//! Source: nestjs-upstream/packages/microservices/enums/transport.enum.ts.

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Transport {
    #[default]
    Tcp = 0,
    Redis = 1,
    Nats = 2,
    Mqtt = 3,
    Grpc = 4,
    Rmq = 5,
    Kafka = 6,
}
