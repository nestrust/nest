#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExternalService {
    PrivateHttp,
    Tcp,
    Redis,
    Nats,
    RabbitMq,
}

impl ExternalService {
    pub fn as_token(self) -> &'static str {
        match self {
            Self::PrivateHttp => "PRIVATE_HTTP",
            Self::Tcp => "TCP",
            Self::Redis => "REDIS",
            Self::Nats => "NATS",
            Self::RabbitMq => "RABBITMQ",
        }
    }
}
