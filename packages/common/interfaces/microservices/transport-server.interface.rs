use crate::interfaces::ApplicationFuture;
pub trait ITransportServer<C>: Send + Sync {
    fn start(&self, context: C) -> ApplicationFuture<'static, ()>;
    fn stop(&self) -> ApplicationFuture<'static, ()>;
}
