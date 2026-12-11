//! Source: nestjs-upstream/packages/microservices/errors/invalid-tcp-data-reception.exception.ts.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidTcpDataReceptionException {
    pub message: String,
}

impl InvalidTcpDataReceptionException {
    pub fn new(error: impl ToString) -> Self {
        let message = if error.to_string().contains("Corrupted length value") {
            "Corrupted length value of the received data supplied in a packet"
        } else {
            "The invalid received message from tcp server"
        };

        Self {
            message: message.to_owned(),
        }
    }
}

impl fmt::Display for InvalidTcpDataReceptionException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for InvalidTcpDataReceptionException {}
