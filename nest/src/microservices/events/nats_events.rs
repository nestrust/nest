//! Source: nestjs-upstream/packages/microservices/events/nats.events.ts.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServersChangedEvent {
    pub added: Vec<String>,
    pub deleted: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NatsStatus {
    Disconnected,
    Reconnecting,
    Connected,
}

impl NatsStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disconnected => "disconnected",
            Self::Reconnecting => "reconnecting",
            Self::Connected => "connected",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NatsEventsMap {
    Disconnect,
    Reconnect,
    Update,
}

impl NatsEventsMap {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disconnect => "disconnect",
            Self::Reconnect => "reconnect",
            Self::Update => "update",
        }
    }
}
