//! Port path for upstream `packages/platform-socket.io/adapters/io-adapter.ts`.

use crate::websockets::adapters::{MessageHandler, WebSocketAdapter as CoreWebSocketAdapter};
use crate::websockets::metadata::GatewayMetadata;

pub type SocketIoAdapter = crate::websockets::adapters::SocketIoAdapter;
pub type SocketIoCreateOptions = crate::websockets::adapters::SocketIoCreateOptions;
pub type SocketIoHandlerResult = crate::websockets::adapters::SocketIoHandlerResult;
pub type SocketIoMappedPayload = crate::websockets::adapters::SocketIoMappedPayload;
pub type SocketIoServer = crate::websockets::adapters::SocketIoServer;
pub type SocketIoSocket = crate::websockets::adapters::SocketIoSocket;
pub type SocketIoValue = crate::websockets::adapters::SocketIoValue;
pub type WsAdapterError = crate::websockets::adapters::WsAdapterError;

/// Upstream class for `packages/platform-socket.io/adapters/io-adapter.ts`.
#[derive(Debug)]
pub struct IoAdapter {
    inner: SocketIoAdapter,
}

impl Default for IoAdapter {
    fn default() -> Self {
        Self::new(None)
    }
}

impl IoAdapter {
    pub fn new(http_server_id: Option<String>) -> Self {
        Self {
            inner: SocketIoAdapter::new(http_server_id),
        }
    }

    pub fn set_force_close_connections(&self, value: bool) {
        self.inner.set_force_close_connections(value);
    }

    pub fn create_socket_io(
        &self,
        port: u16,
        options: Option<SocketIoCreateOptions>,
    ) -> SocketIoServer {
        self.inner.create_socket_io(port, options)
    }

    pub fn create_io_server(&self, port: u16, options: Option<GatewayMetadata>) -> SocketIoServer {
        self.inner.create_io_server(port, options)
    }

    pub fn map_payload(payload: SocketIoValue) -> SocketIoMappedPayload {
        SocketIoAdapter::map_payload(payload)
    }

    pub fn dispatch_response(
        socket: &mut SocketIoSocket,
        response: SocketIoHandlerResult,
        ack: Option<&str>,
        is_ack_handled_manually: bool,
    ) {
        SocketIoAdapter::dispatch_response(socket, response, ack, is_ack_handled_manually);
    }
}

impl CoreWebSocketAdapter for IoAdapter {
    type Server = SocketIoServer;
    type Client = SocketIoSocket;
    type Options = GatewayMetadata;

    fn create(&self, port: u16, options: Option<Self::Options>) -> Self::Server {
        self.inner.create(port, options)
    }

    fn bind_client_disconnect(&self, client: &mut Self::Client, callback_name: &str) {
        self.inner.bind_client_disconnect(client, callback_name);
    }

    fn bind_message_handlers(
        &self,
        socket: &mut Self::Client,
        handlers: &[MessageHandler],
    ) -> Result<(), WsAdapterError> {
        self.inner.bind_message_handlers(socket, handlers)
    }

    fn close(&self, server: &mut Self::Server) -> Result<(), WsAdapterError> {
        self.inner.close(server)
    }
}

/// Traceable server alias for the upstream Socket.IO `Server`.
pub type Server = SocketIoServer;

/// Traceable socket alias for the upstream Socket.IO `Socket`.
pub type Socket = SocketIoSocket;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::websockets::metadata::GatewayNamespace;

    #[test]
    fn io_adapter_alias_creates_namespaced_server_like_upstream_socket_io() {
        let adapter = IoAdapter::new(None);
        let server = adapter.create_socket_io(
            3001,
            Some(SocketIoCreateOptions {
                namespace: Some(GatewayNamespace::exact("/chat")),
                server: None,
            }),
        );

        assert_eq!(server.port, 3001);
        assert_eq!(server.namespace, Some(GatewayNamespace::exact("/chat")));
    }

    #[test]
    fn io_adapter_alias_maps_ack_payload_like_upstream_socket_io() {
        let mapped = IoAdapter::map_payload(SocketIoValue::Array(vec![
            SocketIoValue::String("first".to_owned()),
            SocketIoValue::String("second".to_owned()),
            SocketIoValue::Function("ack".to_owned()),
        ]));

        assert_eq!(mapped.ack, Some("ack".to_owned()));
        assert_eq!(
            mapped.data,
            Some(SocketIoValue::Array(vec![
                SocketIoValue::String("first".to_owned()),
                SocketIoValue::String("second".to_owned()),
            ]))
        );
    }
}
