//! Port path for upstream `packages/websockets/interfaces`.

pub mod gateway_metadata_interface;
pub mod hooks;
pub mod nest_gateway_interface;
pub mod server_and_event_streams_host_interface;
pub mod web_socket_server_interface;
pub mod websockets_entrypoint_metadata_interface;
pub mod ws_response_interface;

pub use crate::websockets::adapters::{WebSocketAdapter, WsResponse};
pub use crate::websockets::context::WebsocketEntrypointDefinition;
pub use crate::websockets::metadata::{GatewayMetadata, NestGateway, ServerAndEventStreamsHost};
pub use web_socket_server_interface::WebSocketServerOptions;
pub use websockets_entrypoint_metadata_interface::WebsocketEntrypointMetadata;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn websocket_server_options_match_upstream_shape() {
        let options = WebSocketServerOptions::new(3001, "/chat");

        assert_eq!(options.port, 3001);
        assert_eq!(options.namespace, "/chat");
    }

    #[test]
    fn websocket_entrypoint_metadata_keeps_unknown_message_payload() {
        let metadata = WebsocketEntrypointMetadata::new(
            3001,
            serde_json::json!({ "event": "message", "data": { "id": 1 } }),
        );

        assert_eq!(metadata.port, 3001);
        assert_eq!(metadata.message["event"], "message");
        assert_eq!(metadata.message["data"]["id"], 1);
    }
}
