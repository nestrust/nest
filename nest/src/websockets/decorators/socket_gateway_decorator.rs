//! Source: nestjs-upstream/packages/websockets/decorators/socket-gateway.decorator.ts.

use crate::websockets::interfaces::gateway_metadata_interface::GatewayMetadata;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebSocketGatewayMetadata {
    pub gateway: bool,
    pub port: u16,
    pub options: GatewayMetadata,
}

impl WebSocketGatewayMetadata {
    pub fn new(port: u16, options: GatewayMetadata) -> Self {
        Self {
            gateway: true,
            port,
            options,
        }
    }

    pub fn default_port(options: GatewayMetadata) -> Self {
        Self::new(0, options)
    }
}

pub fn websocket_gateway(
    port: Option<u16>,
    options: impl Into<Option<GatewayMetadata>>,
) -> WebSocketGatewayMetadata {
    WebSocketGatewayMetadata::new(port.unwrap_or(0), options.into().unwrap_or_default())
}
