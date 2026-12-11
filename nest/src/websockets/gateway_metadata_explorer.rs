//! Source: nestjs-upstream/packages/websockets/gateway-metadata-explorer.ts.

use crate::websockets::enums::WsParamtype;
use crate::websockets::interfaces::nest_gateway_interface::{GatewayMethodMetadata, NestGateway};
use crate::websockets::metadata::HandlerId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageMappingProperties {
    pub message: String,
    pub method_name: String,
    pub callback: HandlerId,
    pub is_ack_handled_manually: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GatewayMetadataExplorer;

impl GatewayMetadataExplorer {
    pub fn new() -> Self {
        Self
    }

    pub fn explore<G: NestGateway>(&self, instance: &G) -> Vec<MessageMappingProperties> {
        instance
            .gateway_metadata()
            .methods()
            .iter()
            .filter_map(|method| self.explore_method_metadata(instance, &method.method_name))
            .collect()
    }

    pub fn explore_method_metadata<G: NestGateway>(
        &self,
        instance: &G,
        method_name: &str,
    ) -> Option<MessageMappingProperties> {
        let metadata = instance
            .gateway_metadata()
            .methods()
            .iter()
            .find(|metadata| metadata.method_name == method_name)?;
        let subscribe_message = metadata.subscribe_message.as_ref()?;

        Some(MessageMappingProperties {
            callback: metadata.handler_id.clone(),
            message: subscribe_message.message.clone(),
            method_name: metadata.method_name.clone(),
            is_ack_handled_manually: self.has_ack_decorator(metadata),
        })
    }

    pub fn scan_for_server_hooks<'a, G: NestGateway>(
        &self,
        instance: &'a G,
    ) -> impl Iterator<Item = &'a str> {
        instance
            .gateway_metadata()
            .server_hooks()
            .iter()
            .map(String::as_str)
    }

    fn has_ack_decorator(&self, metadata: &GatewayMethodMetadata) -> bool {
        metadata.websocket_params.contains(&WsParamtype::Ack)
    }
}
