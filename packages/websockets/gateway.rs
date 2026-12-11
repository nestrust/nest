use crate::{GatewayClient, GatewayContext, GatewayReply, WsException};
use nest_core::{
    helpers::{external_proxy::ExternalCallback, json_value::to_json},
    injector::instance_wrapper::Instance,
};
use serde_json::Value;
use std::{collections::BTreeMap, future::Future, pin::Pin, sync::Arc};

type GatewayFuture = Pin<Box<dyn Future<Output = Result<GatewayReply, WsException>> + Send>>;
type HookFuture = Pin<Box<dyn Future<Output = Result<(), WsException>> + Send>>;
pub type GatewayHandler = Arc<dyn Fn(Value, GatewayContext) -> GatewayFuture + Send + Sync>;
pub type GatewayHook = Arc<dyn Fn(GatewayClient) -> HookFuture + Send + Sync>;

pub struct Gateway {
    pub(crate) namespace: String,
    pub(crate) handlers: BTreeMap<String, GatewayHandler>,
    pub(crate) connection: Option<GatewayHook>,
    pub(crate) disconnect: Option<GatewayHook>,
}
impl Gateway {
    pub fn new(namespace: impl Into<String>) -> Self {
        Self {
            namespace: namespace.into(),
            handlers: BTreeMap::new(),
            connection: None,
            disconnect: None,
        }
    }
    pub fn subscribeMessage<F, Fut>(mut self, event: impl Into<String>, handler: F) -> Self
    where
        F: Fn(Value, GatewayContext) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<GatewayReply, WsException>> + Send + 'static,
    {
        self.handlers.insert(
            event.into(),
            Arc::new(move |value, context| Box::pin(handler(value, context))),
        );
        self
    }
    pub fn subscribeExternalMessage(
        self,
        event: impl Into<String>,
        callback: ExternalCallback,
    ) -> Self {
        self.subscribeMessage(event, move |data, context| {
            let callback = callback.clone();
            async move {
                let result = callback(vec![Arc::new(context.client), Arc::new(data)])
                    .await
                    .map_err(|error| {
                        error
                            .typedCause::<WsException>()
                            .cloned()
                            .unwrap_or_else(WsException::internal)
                    })?;
                externalReply(result)
            }
        })
    }
    pub fn onConnection<F, Fut>(mut self, hook: F) -> Self
    where
        F: Fn(GatewayClient) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(), WsException>> + Send + 'static,
    {
        self.connection = Some(Arc::new(move |client| Box::pin(hook(client))));
        self
    }
    pub fn onDisconnect<F, Fut>(mut self, hook: F) -> Self
    where
        F: Fn(GatewayClient) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(), WsException>> + Send + 'static,
    {
        self.disconnect = Some(Arc::new(move |client| Box::pin(hook(client))));
        self
    }
}
fn externalReply(result: Instance) -> Result<GatewayReply, WsException> {
    let value = if let Some(value) = result.downcast_ref::<Value>() {
        value.clone()
    } else if let Some(value) = result.downcast_ref::<nest_common::HttpValue>() {
        to_json(value).map_err(|_| WsException::internal())?
    } else {
        return Err(WsException::internal());
    };
    if value.is_null() {
        return Ok(GatewayReply::None);
    }
    if let Ok(event) = serde_json::from_value::<crate::WsResponse>(value.clone()) {
        Ok(GatewayReply::Event(event))
    } else {
        Ok(GatewayReply::Value(value))
    }
}
