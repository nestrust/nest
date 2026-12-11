//! Metadata records for WebSocket gateways and message subscriptions.
//!
//! This module aggregates the concrete upstream-parity modules; implementation
//! lives in the physical files that mirror the TypeScript source paths.

use std::collections::HashMap;

pub use crate::websockets::decorators::gateway_server_decorator::{
    WebSocketServerMetadata, websocket_server,
};
pub use crate::websockets::decorators::socket_gateway_decorator::{
    WebSocketGatewayMetadata, websocket_gateway,
};
pub use crate::websockets::decorators::subscribe_message_decorator::{
    SubscribeMessageMetadata, subscribe_message,
};
pub use crate::websockets::factories::server_and_event_streams_factory::ServerAndEventStreamsFactory;
pub use crate::websockets::gateway_metadata_explorer::{
    GatewayMetadataExplorer, MessageMappingProperties,
};
pub use crate::websockets::interfaces::gateway_metadata_interface::{
    GatewayMetadata, GatewayNamespace, SocketIoCompatibility, WebSocketTransport,
};
pub use crate::websockets::interfaces::hooks::{
    OnGatewayConnection, OnGatewayDisconnect, OnGatewayInit,
};
pub use crate::websockets::interfaces::nest_gateway_interface::{
    GatewayMethodMetadata, NestGateway, NestGatewayMetadata,
};
pub use crate::websockets::interfaces::server_and_event_streams_host_interface::{
    ReplaySubject, ServerAndEventStreamsHost, Subject,
};
pub use crate::websockets::sockets_container::{SocketContainerOptions, SocketsContainer};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HandlerId(String);

impl HandlerId {
    pub fn named(name: impl Into<String>) -> Self {
        Self(name.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GatewayMetadataRegistry {
    gateways: HashMap<String, WebSocketGatewayMetadata>,
    subscriptions: HashMap<HandlerId, SubscribeMessageMetadata>,
}

impl GatewayMetadataRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_gateway(
        &mut self,
        token: impl Into<String>,
        metadata: WebSocketGatewayMetadata,
    ) {
        self.gateways.insert(token.into(), metadata);
    }

    pub fn gateway(&self, token: &str) -> Option<&WebSocketGatewayMetadata> {
        self.gateways.get(token)
    }

    pub fn gateways(&self) -> impl Iterator<Item = (&String, &WebSocketGatewayMetadata)> {
        self.gateways.iter()
    }

    pub fn register_subscription(&mut self, metadata: SubscribeMessageMetadata) {
        self.subscriptions
            .insert(metadata.handler_id.clone(), metadata);
    }

    pub fn subscription(&self, handler_id: &HandlerId) -> Option<&SubscribeMessageMetadata> {
        self.subscriptions.get(handler_id)
    }

    pub fn subscriptions(&self) -> impl Iterator<Item = &SubscribeMessageMetadata> {
        self.subscriptions.values()
    }
}
