//! Source: nestjs-upstream/packages/microservices/errors/corrupted-packet-length.exception.ts.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorruptedPacketLengthException {
    pub raw_content_length: String,
}

impl CorruptedPacketLengthException {
    pub fn new(raw_content_length: impl Into<String>) -> Self {
        Self {
            raw_content_length: raw_content_length.into(),
        }
    }
}

impl fmt::Display for CorruptedPacketLengthException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "Corrupted length value \"{}\" supplied in a packet",
            self.raw_content_length
        )
    }
}

impl std::error::Error for CorruptedPacketLengthException {}
