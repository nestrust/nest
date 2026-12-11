//! Source: nestjs-upstream/packages/microservices/events/redis.events.ts.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RedisStatus {
    Disconnected,
    Reconnecting,
    Connected,
}

impl RedisStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disconnected => "disconnected",
            Self::Reconnecting => "reconnecting",
            Self::Connected => "connected",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RedisEventsMap {
    Connect,
    Ready,
    Error,
    Close,
    Reconnecting,
    End,
    Warning,
}

impl RedisEventsMap {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Connect => "connect",
            Self::Ready => "ready",
            Self::Error => "error",
            Self::Close => "close",
            Self::Reconnecting => "reconnecting",
            Self::End => "end",
            Self::Warning => "warning",
        }
    }
}
