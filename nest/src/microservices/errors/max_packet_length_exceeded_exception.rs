//! Source: nestjs-upstream/packages/microservices/errors/max-packet-length-exceeded.exception.ts.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaxPacketLengthExceededException {
    pub length: usize,
}

impl MaxPacketLengthExceededException {
    pub fn new(length: usize) -> Self {
        Self { length }
    }
}

impl fmt::Display for MaxPacketLengthExceededException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "The packet length ({}) exceeds the maximum allowed length",
            self.length
        )
    }
}

impl std::error::Error for MaxPacketLengthExceededException {}
