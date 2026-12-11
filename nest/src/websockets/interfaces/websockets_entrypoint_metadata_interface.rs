//! Port of upstream `packages/websockets/interfaces/websockets-entrypoint-metadata.interface.ts`.

#[derive(Debug, Clone, PartialEq)]
pub struct WebsocketEntrypointMetadata {
    pub port: u16,
    pub message: serde_json::Value,
}

impl WebsocketEntrypointMetadata {
    pub fn new(port: u16, message: serde_json::Value) -> Self {
        Self { port, message }
    }
}
