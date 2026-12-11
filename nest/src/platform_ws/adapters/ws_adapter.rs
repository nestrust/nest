//! Port path for upstream `packages/platform-ws/adapters/ws-adapter.ts`.

use crate::websockets::adapters::{MessageHandler, WebSocketAdapter as CoreWebSocketAdapter};
use crate::websockets::metadata::GatewayMetadata;

pub type ParsedWsMessage = crate::websockets::adapters::ParsedWsMessage;
pub type PlatformHttpServer = crate::websockets::adapters::PlatformHttpServer;
pub type PlatformWsAdapter = crate::websockets::adapters::PlatformWsAdapter;
pub type PlatformWsClient = crate::websockets::adapters::PlatformWsClient;
pub type PlatformWsCreateOptions = crate::websockets::adapters::PlatformWsCreateOptions;
pub type PlatformWsHandlerInvocation = crate::websockets::adapters::PlatformWsHandlerInvocation;
pub type PlatformWsMessageParser = crate::websockets::adapters::PlatformWsMessageParser;
pub type PlatformWsReadyState = crate::websockets::adapters::PlatformWsReadyState;
pub type PlatformWsServer = crate::websockets::adapters::PlatformWsServer;
pub type WsAdapterError = crate::websockets::adapters::WsAdapterError;

/// Upstream class for `packages/platform-ws/adapters/ws-adapter.ts`.
#[derive(Debug, Default)]
pub struct WsAdapter {
    inner: PlatformWsAdapter,
}

impl WsAdapter {
    pub fn new() -> Self {
        Self {
            inner: PlatformWsAdapter::new(),
        }
    }

    pub fn force_close_connections(&self) -> bool {
        self.inner.force_close_connections()
    }

    pub fn set_force_close_connections(&self, value: bool) {
        self.inner.set_force_close_connections(value);
    }

    pub fn set_message_parser(&self, parser: PlatformWsMessageParser) {
        self.inner.set_message_parser(parser);
    }

    pub fn http_servers_registry(&self) -> std::collections::HashMap<u16, PlatformHttpServer> {
        self.inner.http_servers_registry()
    }

    pub fn ws_servers_registry(&self) -> std::collections::HashMap<u16, Vec<PlatformWsServer>> {
        self.inner.ws_servers_registry()
    }

    pub fn create_platform_ws(
        &self,
        port: u16,
        options: Option<PlatformWsCreateOptions>,
    ) -> Result<PlatformWsServer, WsAdapterError> {
        self.inner.create_platform_ws(port, options)
    }

    pub fn bind_message_handler(
        &self,
        data: &[u8],
        handlers: &[MessageHandler],
    ) -> Option<PlatformWsHandlerInvocation> {
        self.inner.bind_message_handler(data, handlers)
    }

    pub fn select_ws_server_for_upgrade(
        &self,
        port: u16,
        request_url: &str,
        host: &str,
    ) -> Result<Option<PlatformWsServer>, WsAdapterError> {
        self.inner
            .select_ws_server_for_upgrade(port, request_url, host)
    }

    pub fn bind_error_handler(&self, server: PlatformWsServer) -> PlatformWsServer {
        self.inner.bind_error_handler(server)
    }
}

impl CoreWebSocketAdapter for WsAdapter {
    type Server = PlatformWsServer;
    type Client = PlatformWsClient;
    type Options = GatewayMetadata;

    fn create(&self, port: u16, options: Option<Self::Options>) -> Self::Server {
        self.inner.create(port, options)
    }

    fn bind_message_handlers(
        &self,
        client: &mut Self::Client,
        handlers: &[MessageHandler],
    ) -> Result<(), WsAdapterError> {
        self.inner.bind_message_handlers(client, handlers)
    }

    fn bind_client_disconnect(&self, client: &mut Self::Client, callback_name: &str) {
        self.inner.bind_client_disconnect(client, callback_name);
    }

    fn close(&self, server: &mut Self::Server) -> Result<(), WsAdapterError> {
        self.inner.close(server)
    }

    fn dispose(&self) -> Result<(), WsAdapterError> {
        self.inner.dispose()
    }
}

/// Traceable server alias for the upstream `ws` package server instance.
pub type WsServer = PlatformWsServer;

/// Traceable client alias for the upstream `ws` package socket instance.
pub type WsClient = PlatformWsClient;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::websockets::metadata::GatewayNamespace;

    #[test]
    fn ws_adapter_alias_rejects_namespaces_like_upstream_platform_ws() {
        let adapter = WsAdapter::new();
        let error = adapter
            .create_platform_ws(
                3001,
                Some(PlatformWsCreateOptions {
                    namespace: Some(GatewayNamespace::exact("/chat")),
                    server: None,
                    path: None,
                }),
            )
            .expect_err("platform ws should reject namespaces");

        assert!(error.message.contains("does not support namespaces"));
        assert!(error.message.contains("@nestjs/platform-socket.io"));
    }

    #[test]
    fn ws_client_alias_only_sends_when_open() {
        let mut client = WsClient::default();
        client.send_json_response(&serde_json::json!({ "event": "message" }));
        client.ready_state = PlatformWsReadyState::Closed;
        client.send_json_response(&serde_json::json!({ "event": "ignored" }));

        assert_eq!(client.sent_messages, vec![r#"{"event":"message"}"#]);
    }
}
