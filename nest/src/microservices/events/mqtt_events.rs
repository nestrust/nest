//! Source: nestjs-upstream/packages/microservices/events/mqtt.events.ts.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MqttStatus {
    Disconnected,
    Reconnecting,
    Connected,
    Closed,
}

impl MqttStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disconnected => "disconnected",
            Self::Reconnecting => "reconnecting",
            Self::Connected => "connected",
            Self::Closed => "closed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MqttEventsMap {
    Connect,
    Reconnect,
    Disconnect,
    Close,
    Offline,
    End,
    Error,
    PacketReceive,
    PacketSend,
}

impl MqttEventsMap {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Connect => "connect",
            Self::Reconnect => "reconnect",
            Self::Disconnect => "disconnect",
            Self::Close => "close",
            Self::Offline => "offline",
            Self::End => "end",
            Self::Error => "error",
            Self::PacketReceive => "packetreceive",
            Self::PacketSend => "packetsend",
        }
    }
}
