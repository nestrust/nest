//! Source: nestjs-upstream/packages/websockets/socket-module.ts.

use std::fmt;

use crate::websockets::adapters::{BaseWsInstance, WebSocketAdapter, WsAdapterError};
use crate::websockets::context::ws_context_creator::WsHandlerContext;
use crate::websockets::errors::InvalidSocketPortException;
use crate::websockets::interfaces::gateway_metadata_interface::GatewayMetadata;
use crate::websockets::interfaces::nest_gateway_interface::NestGateway;
use crate::websockets::socket_server_provider::SocketServerProvider;
use crate::websockets::web_sockets_controller::WebSocketsController;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SocketModuleOptions {
    pub force_close_connections: bool,
}

#[derive(Debug, Clone)]
pub struct GatewayProvider<'a, G> {
    pub instance: &'a G,
    pub gateway_class_name: String,
    pub module_name: String,
    pub wrapper_id: String,
    pub port: i32,
    pub options: GatewayMetadata,
    pub is_not_metatype: bool,
    pub has_gateway_metadata: bool,
}

impl<'a, G> GatewayProvider<'a, G> {
    pub fn gateway(
        instance: &'a G,
        gateway_class_name: impl Into<String>,
        module_name: impl Into<String>,
        wrapper_id: impl Into<String>,
        port: i32,
        options: GatewayMetadata,
    ) -> Self {
        Self {
            instance,
            gateway_class_name: gateway_class_name.into(),
            module_name: module_name.into(),
            wrapper_id: wrapper_id.into(),
            port,
            options,
            is_not_metatype: false,
            has_gateway_metadata: true,
        }
    }
}

#[derive(Debug)]
pub struct SocketModule<A>
where
    A: WebSocketAdapter<Options = GatewayMetadata>,
    A::Server: BaseWsInstance + Clone + fmt::Debug,
{
    server_provider: SocketServerProvider<A>,
    web_sockets_controller: WebSocketsController,
    is_adapter_initialized: bool,
    options: SocketModuleOptions,
}

impl<A> SocketModule<A>
where
    A: WebSocketAdapter<Options = GatewayMetadata>,
    A::Server: BaseWsInstance + Clone + fmt::Debug,
{
    pub fn new(adapter: A, options: SocketModuleOptions) -> Self {
        Self {
            server_provider: SocketServerProvider::new(adapter),
            web_sockets_controller: WebSocketsController::new(),
            is_adapter_initialized: false,
            options,
        }
    }

    pub fn server_provider(&self) -> &SocketServerProvider<A> {
        &self.server_provider
    }

    pub fn is_adapter_initialized(&self) -> bool {
        self.is_adapter_initialized
    }

    pub fn force_close_connections(&self) -> bool {
        self.options.force_close_connections
    }

    pub fn connect_all_gateways<'a, G>(
        &mut self,
        providers: impl IntoIterator<Item = GatewayProvider<'a, G>>,
    ) -> Result<Vec<WsHandlerContext>, InvalidSocketPortException>
    where
        G: NestGateway + 'a,
    {
        let mut contexts = Vec::new();
        for provider in providers {
            if let Some(mut connected) = self.connect_gateway_to_server(provider)? {
                contexts.append(&mut connected);
            }
        }
        Ok(contexts)
    }

    pub fn connect_gateway_to_server<G>(
        &mut self,
        provider: GatewayProvider<'_, G>,
    ) -> Result<Option<Vec<WsHandlerContext>>, InvalidSocketPortException>
    where
        G: NestGateway,
    {
        if provider.is_not_metatype || !provider.has_gateway_metadata {
            return Ok(None);
        }
        if !self.is_adapter_initialized {
            self.initialize_adapter();
        }

        let contexts = self.web_sockets_controller.connect_gateway_to_server(
            provider.instance,
            provider.gateway_class_name,
            provider.port,
            provider.options.clone(),
            provider.module_name,
            provider.wrapper_id,
        )?;
        self.server_provider
            .scan_for_socket_server(provider.options, provider.port as u16);

        Ok(Some(contexts))
    }

    pub fn close(&mut self) -> Result<(), WsAdapterError> {
        if !self.is_adapter_initialized {
            return Ok(());
        }

        self.server_provider.close_all()
    }

    fn initialize_adapter(&mut self) {
        self.is_adapter_initialized = true;
    }
}
