//! Source: nestjs-upstream/packages/microservices/errors/net-socket-closed.exception.ts.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetSocketClosedException;

impl fmt::Display for NetSocketClosedException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("The net socket is closed.")
    }
}

impl std::error::Error for NetSocketClosedException {}
