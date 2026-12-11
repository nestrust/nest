//! Source: nestjs-upstream/packages/websockets/errors/invalid-socket-port.exception.ts.

use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidSocketPortException {
    pub port: String,
    pub gateway_type: String,
}

impl InvalidSocketPortException {
    pub fn new(port: impl ToString, gateway_type: impl Into<String>) -> Self {
        Self {
            port: port.to_string(),
            gateway_type: gateway_type.into(),
        }
    }
}

impl fmt::Display for InvalidSocketPortException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "Invalid port ({}) in gateway {}",
            self.port, self.gateway_type
        )
    }
}

impl Error for InvalidSocketPortException {}
