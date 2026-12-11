//! Source: nestjs-upstream/packages/microservices/events/kafka.events.ts.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KafkaStatus {
    Disconnected,
    Connected,
    Crashed,
    Stopped,
    Rebalancing,
}

impl KafkaStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disconnected => "disconnected",
            Self::Connected => "connected",
            Self::Crashed => "crashed",
            Self::Stopped => "stopped",
            Self::Rebalancing => "rebalancing",
        }
    }
}
