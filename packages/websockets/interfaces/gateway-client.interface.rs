use super::WsResponse;
use crate::WsException;
use serde_json::Value;
use std::{future::Future, pin::Pin, sync::Arc};

type SendFuture = Pin<Box<dyn Future<Output = Result<(), WsException>> + Send>>;
type SendEvent = Arc<dyn Fn(WsResponse) -> SendFuture + Send + Sync>;

#[derive(Clone)]
pub struct GatewayClient {
    id: String,
    namespace: String,
    send: SendEvent,
}
impl GatewayClient {
    pub fn new<F, Fut>(id: String, namespace: String, send: F) -> Self
    where
        F: Fn(WsResponse) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(), WsException>> + Send + 'static,
    {
        Self {
            id,
            namespace,
            send: Arc::new(move |event| Box::pin(send(event))),
        }
    }
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn namespace(&self) -> &str {
        &self.namespace
    }
    pub async fn emit(&self, event: impl Into<String>, data: Value) -> Result<(), WsException> {
        (self.send)(WsResponse {
            event: event.into(),
            data,
        })
        .await
    }
}
#[derive(Clone)]
pub struct GatewayContext {
    pub client: GatewayClient,
    pub event: String,
}
