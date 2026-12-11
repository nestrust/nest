#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Transport {
    TCP,
    REDIS,
    NATS,
    MQTT,
    GRPC,
    RMQ,
    KAFKA,
}
