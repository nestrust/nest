//! Source: nestjs-upstream/packages/microservices/events/rmq.events.ts.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RmqStatus {
    Disconnected,
    Connected,
    Blocked,
    Unblocked,
}

impl RmqStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disconnected => "disconnected",
            Self::Connected => "connected",
            Self::Blocked => "blocked",
            Self::Unblocked => "unblocked",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RmqEventsMap {
    Error,
    Disconnect,
    Connect,
    Blocked,
    Unblocked,
}

impl RmqEventsMap {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Disconnect => "disconnect",
            Self::Connect => "connect",
            Self::Blocked => "blocked",
            Self::Unblocked => "unblocked",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RmqBlockedEvent {
    pub reason: String,
}
