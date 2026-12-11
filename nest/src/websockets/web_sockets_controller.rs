//! Source: nestjs-upstream/packages/websockets/web-sockets-controller.ts.

use crate::websockets::adapters::{BaseWsInstance, MessageHandler, WebSocketAdapter};
use crate::websockets::context::ws_context_creator::WsContextCreator;
use crate::websockets::context::ws_context_creator::WsHandlerContext;
use crate::websockets::errors::InvalidSocketPortException;
use crate::websockets::gateway_metadata_explorer::{
    GatewayMetadataExplorer, MessageMappingProperties,
};
use crate::websockets::interfaces::gateway_metadata_interface::GatewayMetadata;
use crate::websockets::interfaces::nest_gateway_interface::NestGateway;
use crate::websockets::interfaces::server_and_event_streams_host_interface::{
    ServerAndEventStreamsHost, Subject,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebsocketEntrypointDefinition {
    pub r#type: &'static str,
    pub method_name: String,
    pub class_name: String,
    pub class_node_id: String,
    pub port: u16,
    pub key: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebSocketsController {
    metadata_explorer: GatewayMetadataExplorer,
    preview: bool,
    entrypoint_definitions: Vec<WebsocketEntrypointDefinition>,
}

impl Default for WebSocketsController {
    fn default() -> Self {
        Self::new()
    }
}

impl WebSocketsController {
    pub fn new() -> Self {
        Self {
            metadata_explorer: GatewayMetadataExplorer::new(),
            preview: false,
            entrypoint_definitions: Vec::new(),
        }
    }

    pub fn preview(mut self) -> Self {
        self.preview = true;
        self
    }

    pub fn connect_gateway_to_server<G: NestGateway>(
        &mut self,
        instance: &G,
        gateway_class_name: impl Into<String>,
        port: i32,
        options: GatewayMetadata,
        module_key: impl Into<String>,
        instance_wrapper_id: impl Into<String>,
    ) -> Result<Vec<WsHandlerContext>, InvalidSocketPortException> {
        let gateway_class_name = gateway_class_name.into();
        if !(0..=u16::MAX as i32).contains(&port) {
            return Err(InvalidSocketPortException::new(port, gateway_class_name));
        }

        Ok(self.subscribe_to_server_events(
            instance,
            gateway_class_name,
            options,
            port as u16,
            module_key,
            instance_wrapper_id,
        ))
    }

    pub fn subscribe_to_server_events<G: NestGateway>(
        &mut self,
        instance: &G,
        gateway_class_name: impl Into<String>,
        _options: GatewayMetadata,
        port: u16,
        module_key: impl Into<String>,
        instance_wrapper_id: impl Into<String>,
    ) -> Vec<WsHandlerContext> {
        let gateway_class_name = gateway_class_name.into();
        let module_key = module_key.into();
        let instance_wrapper_id = instance_wrapper_id.into();
        let message_handlers = self.metadata_explorer.explore(instance);
        self.inspect_entrypoint_definitions(
            gateway_class_name.clone(),
            port,
            &message_handlers,
            instance_wrapper_id,
        );

        if self.preview {
            return Vec::new();
        }

        message_handlers
            .into_iter()
            .map(|handler| {
                WsContextCreator::new().create(
                    gateway_class_name.clone(),
                    handler.callback,
                    handler.message,
                    module_key.clone(),
                    handler.method_name,
                    2,
                )
            })
            .collect()
    }

    pub fn subscribe_events<S, C, O, A>(
        &self,
        adapter: &A,
        server_host: &mut ServerAndEventStreamsHost<S, Vec<String>>,
        subscribers_map: &[MessageMappingProperties],
    ) where
        A: WebSocketAdapter<Server = S, Client = C, Options = O>,
        S: BaseWsInstance + Clone,
    {
        let handler_name = self.get_connection_handler_name(subscribers_map);
        adapter.bind_client_connect(&mut server_host.server, &handler_name);
    }

    pub fn get_connection_handler_name(
        &self,
        subscribers_map: &[MessageMappingProperties],
    ) -> String {
        let messages = subscribers_map
            .iter()
            .map(|mapping| mapping.message.as_str())
            .collect::<Vec<_>>()
            .join(",");
        format!("connection:{messages}")
    }

    pub fn record_connection(&self, connection: &mut Subject<Vec<String>>, args: Vec<String>) {
        connection.next(args);
    }

    pub fn subscribe_messages(
        &self,
        subscribers_map: &[MessageMappingProperties],
    ) -> Vec<MessageHandler> {
        subscribers_map
            .iter()
            .map(|handler| {
                let mut message_handler =
                    MessageHandler::new(handler.message.clone(), handler.callback.as_str());
                if handler.is_ack_handled_manually {
                    message_handler = message_handler.with_manual_ack();
                }
                message_handler
            })
            .collect()
    }

    pub fn inspect_entrypoint_definitions(
        &mut self,
        class_name: String,
        port: u16,
        message_handlers: &[MessageMappingProperties],
        instance_wrapper_id: String,
    ) {
        self.entrypoint_definitions
            .extend(
                message_handlers
                    .iter()
                    .map(|handler| WebsocketEntrypointDefinition {
                        r#type: "websocket",
                        method_name: handler.method_name.clone(),
                        class_name: class_name.clone(),
                        class_node_id: instance_wrapper_id.clone(),
                        port,
                        key: handler.message.clone(),
                        message: handler.message.clone(),
                    }),
            );
    }

    pub fn entrypoint_definitions(&self) -> &[WebsocketEntrypointDefinition] {
        &self.entrypoint_definitions
    }
}
