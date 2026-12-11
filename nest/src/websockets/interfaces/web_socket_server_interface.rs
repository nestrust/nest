//! Port of upstream `packages/websockets/interfaces/web-socket-server.interface.ts`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebSocketServerOptions {
    pub port: u16,
    pub namespace: String,
}

impl WebSocketServerOptions {
    pub fn new(port: u16, namespace: impl Into<String>) -> Self {
        Self {
            port,
            namespace: namespace.into(),
        }
    }
}
