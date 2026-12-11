//! Packet records ported from upstream `packet.interface.ts`.

use std::fmt;

use super::patterns::MicroservicePattern;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PacketId(pub String);

impl PacketId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadPacket<T = String, P = MicroservicePattern> {
    pub pattern: P,
    pub data: T,
    pub id: Option<PacketId>,
}

impl<T, P> ReadPacket<T, P> {
    pub fn new(pattern: P, data: T) -> Self {
        Self {
            pattern,
            data,
            id: None,
        }
    }

    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(PacketId::new(id));
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WritePacket<T = String, E = String> {
    pub err: Option<E>,
    pub response: Option<T>,
    pub is_disposed: bool,
    pub status: Option<String>,
    pub id: Option<PacketId>,
}

impl<T, E> WritePacket<T, E> {
    pub fn response(response: T) -> Self {
        Self {
            err: None,
            response: Some(response),
            is_disposed: false,
            status: None,
            id: None,
        }
    }

    pub fn error(err: E) -> Self {
        Self {
            err: Some(err),
            response: None,
            is_disposed: false,
            status: None,
            id: None,
        }
    }

    pub fn disposed(mut self) -> Self {
        self.is_disposed = true;
        self
    }

    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(PacketId::new(id));
        self
    }
}

pub type OutgoingRequest<T = String> = ReadPacket<T>;
pub type IncomingRequest<T = String> = ReadPacket<T>;
pub type OutgoingEvent<T = String> = ReadPacket<T>;
pub type IncomingEvent<T = String> = ReadPacket<T>;
pub type IncomingResponse<T = String, E = String> = WritePacket<T, E>;
pub type OutgoingResponse<T = String, E = String> = WritePacket<T, E>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidMessageException {
    pub message: String,
}

impl InvalidMessageException {
    pub fn new() -> Self {
        Self {
            message: "The invalid data or message pattern (undefined/null)".to_owned(),
        }
    }
}

impl Default for InvalidMessageException {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for InvalidMessageException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for InvalidMessageException {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_packet_can_carry_request_id() {
        let packet = ReadPacket::new(MicroservicePattern::from("sum"), "1,2").with_id("abc");

        assert_eq!(packet.id.unwrap().as_str(), "abc");
    }

    #[test]
    fn write_packet_tracks_response_error_and_disposal() {
        let response = WritePacket::<_, String>::response("ok").with_id("reply");
        let error = WritePacket::<String, _>::error("failed").disposed();

        assert_eq!(response.response, Some("ok"));
        assert_eq!(response.id.unwrap().as_str(), "reply");
        assert_eq!(error.err, Some("failed"));
        assert!(error.is_disposed);
    }

    #[test]
    fn invalid_message_exception_matches_upstream_message() {
        assert_eq!(
            InvalidMessageException::new().to_string(),
            "The invalid data or message pattern (undefined/null)"
        );
    }
}
