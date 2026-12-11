use crate::{HttpError, HttpRequest, ResponseRef, interfaces::ApplicationFuture};
use std::{future::Future, pin::Pin, sync::Arc};
pub type WsMessageHandler = Arc<
    dyn Fn(
            Arc<HttpRequest>,
            ResponseRef,
        ) -> Pin<Box<dyn Future<Output = Result<(), HttpError>> + Send>>
        + Send
        + Sync,
>;
pub trait WebSocketAdapter<C, Config, Server>: Send + Sync {
    fn rejectClients(&self) -> Result<(), String>;
    fn register(
        &self,
        context: C,
        config: Config,
        server: Server,
    ) -> ApplicationFuture<'static, ()>;
    fn acceptClients(&self) -> Result<(), String>;
    fn close(&self) -> ApplicationFuture<'static, ()>;
}
