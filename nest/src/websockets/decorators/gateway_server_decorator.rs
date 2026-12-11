//! Source: nestjs-upstream/packages/websockets/decorators/gateway-server.decorator.ts.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebSocketServerMetadata {
    pub is_server: bool,
    pub property_key: String,
    pub default_value_is_null: bool,
}

pub fn websocket_server(property_key: impl Into<String>) -> WebSocketServerMetadata {
    WebSocketServerMetadata {
        is_server: true,
        property_key: property_key.into(),
        default_value_is_null: true,
    }
}
