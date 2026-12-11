//! Source: nestjs-upstream/packages/websockets/interfaces/gateway-metadata.interface.ts.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GatewayNamespace {
    Exact(String),
    Pattern(String),
}

impl GatewayNamespace {
    pub fn exact(namespace: impl Into<String>) -> Self {
        Self::Exact(namespace.into())
    }

    pub fn pattern(pattern: impl Into<String>) -> Self {
        Self::Pattern(pattern.into())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebSocketTransport {
    Polling,
    WebSocket,
}

/// Compatibility mode for Socket.IO protocol behavior.
///
/// NestJS exposes the Socket.IO `allowEIO3` option to let v2 clients connect to
/// newer Socket.IO servers. Rust transport adapters should translate this enum
/// into the equivalent engine/protocol option when they support Socket.IO.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SocketIoCompatibility {
    #[default]
    Current,
    AllowEngineIo3,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GatewayMetadata {
    pub namespace: Option<GatewayNamespace>,
    pub path: Option<String>,
    pub server: Option<String>,
    pub serve_client: Option<bool>,
    pub connect_timeout_ms: Option<u64>,
    pub ping_timeout_ms: Option<u64>,
    pub ping_interval_ms: Option<u64>,
    pub upgrade_timeout_ms: Option<u64>,
    pub max_http_buffer_size: Option<usize>,
    pub transports: Vec<WebSocketTransport>,
    pub allow_upgrades: Option<bool>,
    pub per_message_deflate: Option<bool>,
    pub http_compression: Option<bool>,
    pub socket_io_compatibility: SocketIoCompatibility,
    pub destroy_upgrade: Option<bool>,
    pub destroy_upgrade_timeout_ms: Option<u64>,
}

impl GatewayMetadata {
    pub fn with_namespace(mut self, namespace: GatewayNamespace) -> Self {
        self.namespace = Some(namespace);
        self
    }

    pub fn with_path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    pub fn with_transport(mut self, transport: WebSocketTransport) -> Self {
        self.transports.push(transport);
        self
    }

    pub fn allow_engine_io_3(mut self) -> Self {
        self.socket_io_compatibility = SocketIoCompatibility::AllowEngineIo3;
        self
    }
}
