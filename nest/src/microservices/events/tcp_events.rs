//! Source: nestjs-upstream/packages/microservices/events/tcp.events.ts.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TcpStatus {
    Disconnected,
    Connected,
}

impl TcpStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disconnected => "disconnected",
            Self::Connected => "connected",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TcpEventsMap {
    Error,
    Connect,
    End,
    Close,
    Timeout,
    Drain,
    Lookup,
    Listening,
}

impl TcpEventsMap {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Connect => "connect",
            Self::End => "end",
            Self::Close => "close",
            Self::Timeout => "timeout",
            Self::Drain => "drain",
            Self::Lookup => "lookup",
            Self::Listening => "listening",
        }
    }
}
