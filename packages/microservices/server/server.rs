use crate::{ReadPacket, RpcContext, RpcException, WritePacket, transformPatternToRoute};
use futures_util::{Stream, StreamExt};
use nest_core::{
    HttpError, NativeResultStream, RouteFailure, helpers::external_proxy::ExternalCallback,
    helpers::json_value::to_json, injector::instance_wrapper::Instance,
};
use serde_json::Value;
use std::{
    collections::HashMap,
    future::Future,
    pin::Pin,
    sync::{Arc, RwLock},
};

pub type RpcStream = Pin<Box<dyn Stream<Item = Result<Value, RpcException>> + Send + 'static>>;
type HandlerFuture = Pin<Box<dyn Future<Output = Result<RpcResult, RpcException>> + Send>>;
pub type MessageHandler = Arc<dyn Fn(Value, RpcContext) -> HandlerFuture + Send + Sync>;
pub enum RpcResult {
    Value(Value),
    Stream(RpcStream),
    Empty,
}
impl RpcResult {
    pub fn intoStream(self) -> RpcStream {
        match self {
            Self::Value(value) => Box::pin(futures_util::stream::iter([Ok(value)])),
            Self::Stream(stream) => stream,
            Self::Empty => Box::pin(futures_util::stream::empty()),
        }
    }
}
#[derive(Default)]
struct Handlers {
    message: Option<MessageHandler>,
    events: Vec<MessageHandler>,
}
#[derive(Default)]
pub struct Server {
    handlers: RwLock<HashMap<String, Handlers>>,
}
impl Server {
    #[cfg(any(
        feature = "redis",
        feature = "nats",
        feature = "mqtt",
        feature = "kafka"
    ))]
    pub(crate) fn patterns(&self) -> Vec<String> {
        self.handlers.read().unwrap().keys().cloned().collect()
    }
    pub(crate) async fn dispatch<F, Fut>(
        &self,
        packet: ReadPacket,
        context: RpcContext,
        mut reply: F,
    ) -> bool
    where
        F: FnMut(WritePacket) -> Fut,
        Fut: Future<Output = bool>,
    {
        use nest_core::helpers::rethrow::invoke_callback;
        let Some(id) = packet.id.clone() else {
            return matches!(
                invoke_callback(|| self.handleEvent(packet, context)).await,
                Ok(Ok(()))
            );
        };
        let result = invoke_callback(|| self.handleMessage(packet, context))
            .await
            .unwrap_or_else(|_| Err(RpcException::internal()));
        let mut stream = match result {
            Ok(result) => result.intoStream(),
            Err(error) => {
                return reply(WritePacket::error(&id, error.intoError())).await;
            }
        };
        loop {
            let response = match invoke_callback(|| stream.next()).await {
                Ok(Some(Ok(value))) => WritePacket::next(&id, value),
                Ok(Some(Err(error))) => WritePacket::error(&id, error.intoError()),
                Ok(None) => WritePacket::complete(&id),
                Err(_) => WritePacket::error(&id, RpcException::internal().intoError()),
            };
            let complete = response.isDisposed;
            if !reply(response).await {
                return false;
            }
            if complete {
                return true;
            }
        }
    }
    pub fn addHandler<F, Fut>(&self, pattern: impl Into<Value>, isEventHandler: bool, callback: F)
    where
        F: Fn(Value, RpcContext) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<RpcResult, RpcException>> + Send + 'static,
    {
        let handler: MessageHandler =
            Arc::new(move |value, context| Box::pin(callback(value, context)));
        let pattern = transformPatternToRoute(&pattern.into());
        let old = {
            let mut handlers = self.handlers.write().unwrap();
            let entry = handlers.entry(pattern).or_default();
            if isEventHandler {
                entry.events.push(handler);
                None
            } else {
                entry.message.replace(handler)
            }
        };
        drop(old);
    }
    pub fn addExternalHandler(
        &self,
        pattern: impl Into<Value>,
        isEventHandler: bool,
        callback: ExternalCallback,
    ) {
        self.addHandler(pattern, isEventHandler, move |data, context| {
            let callback = callback.clone();
            async move {
                let args: Vec<Instance> = vec![Arc::new(data), Arc::new(context)];
                let result = callback(args).await.map_err(externalError)?;
                if let Some(stream) = result.downcast_ref::<NativeResultStream>() {
                    let stream = stream.takeStream().map_err(|_| RpcException::internal())?;
                    return Ok(RpcResult::Stream(Box::pin(stream.map(|value| {
                        value
                            .map_err(|_| RpcException::internal())
                            .and_then(responseValue)
                    }))));
                }
                responseValue(result).map(RpcResult::Value)
            }
        });
    }
    pub async fn handleMessage(
        &self,
        message: ReadPacket,
        scope: RpcContext,
    ) -> Result<RpcResult, RpcException> {
        let handler = self
            .handlers
            .read()
            .unwrap()
            .get(&scope.pattern)
            .and_then(|handlers| {
                handlers
                    .message
                    .clone()
                    .or_else(|| handlers.events.first().cloned())
            });
        match handler {
            Some(handler) => handler(message.data, scope).await,
            None => Err(RpcException::new(
                "There is no matching message handler defined in the remote service.",
            )),
        }
    }
    pub async fn handleEvent(
        &self,
        event: ReadPacket,
        scope: RpcContext,
    ) -> Result<(), RpcException> {
        let handlers = self
            .handlers
            .read()
            .unwrap()
            .get(&scope.pattern)
            .map(|handlers| {
                if handlers.events.is_empty() {
                    handlers.message.iter().cloned().collect()
                } else {
                    handlers.events.clone()
                }
            })
            .unwrap_or_default();
        for handler in handlers {
            let result = handler(event.data.clone(), scope.clone()).await?;
            let mut stream = result.intoStream();
            while let Some(result) = stream.next().await {
                result?;
            }
        }
        Ok(())
    }
}
fn responseValue(value: Instance) -> Result<Value, RpcException> {
    if let Some(error) = value.downcast_ref::<RouteFailure>() {
        return Err(externalError(error.0.clone()));
    }
    if let Some(value) = value.downcast_ref::<Value>() {
        return Ok(value.clone());
    }
    if let Some(value) = value.downcast_ref::<nest_common::HttpValue>() {
        return to_json(value).map_err(|_| RpcException::internal());
    }
    Err(RpcException::internal())
}
fn externalError(error: HttpError) -> RpcException {
    error
        .typedCause::<RpcException>()
        .cloned()
        .unwrap_or_else(RpcException::internal)
}
