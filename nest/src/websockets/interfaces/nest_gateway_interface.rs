//! Source: nestjs-upstream/packages/websockets/interfaces/nest-gateway.interface.ts.

use crate::websockets::decorators::subscribe_message_decorator::SubscribeMessageMetadata;
use crate::websockets::enums::WsParamtype;
use crate::websockets::metadata::HandlerId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GatewayMethodMetadata {
    pub method_name: String,
    pub handler_id: HandlerId,
    pub subscribe_message: Option<SubscribeMessageMetadata>,
    pub websocket_params: Vec<WsParamtype>,
}

impl GatewayMethodMetadata {
    pub fn new(method_name: impl Into<String>, handler_id: HandlerId) -> Self {
        Self {
            method_name: method_name.into(),
            handler_id,
            subscribe_message: None,
            websocket_params: Vec::new(),
        }
    }

    pub fn with_subscribe_message(mut self, message: impl Into<String>) -> Self {
        self.subscribe_message = Some(SubscribeMessageMetadata::new(
            self.handler_id.clone(),
            message,
        ));
        self
    }

    pub fn with_websocket_param(mut self, param_type: WsParamtype) -> Self {
        self.websocket_params.push(param_type);
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NestGatewayMetadata {
    methods: Vec<GatewayMethodMetadata>,
    server_hooks: Vec<String>,
}

impl NestGatewayMetadata {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_method(mut self, metadata: GatewayMethodMetadata) -> Self {
        self.methods.push(metadata);
        self
    }

    pub fn with_server_hook(mut self, property: impl Into<String>) -> Self {
        self.server_hooks.push(property.into());
        self
    }

    pub fn methods(&self) -> &[GatewayMethodMetadata] {
        &self.methods
    }

    pub fn server_hooks(&self) -> &[String] {
        &self.server_hooks
    }
}

/// Rust analogue of upstream `NestGateway`.
///
/// The TypeScript interface has optional lifecycle methods. Rust implementors
/// can opt into the narrower hook traits, while this marker keeps a traceable
/// gateway metadata carrier for explorer tests and registration.
pub trait NestGateway {
    fn gateway_metadata(&self) -> &NestGatewayMetadata;
}
