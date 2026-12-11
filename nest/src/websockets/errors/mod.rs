//! Port path for upstream `packages/websockets/errors`.

pub mod invalid_socket_port_exception;
pub mod ws_exception;

pub use invalid_socket_port_exception::InvalidSocketPortException;
pub use ws_exception::{WsException, WsExceptionError};
