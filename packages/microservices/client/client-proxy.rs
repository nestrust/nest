use crate::{PacketMetadata, RpcException};
use futures_util::{Stream, StreamExt};
use serde_json::Value;
use std::{future::Future, pin::Pin};

pub type ResponseStream = Pin<Box<dyn Stream<Item = Result<Value, RpcException>> + Send + 'static>>;
pub type ClientFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, RpcException>> + Send + 'a>>;
pub trait ClientProxy: Send + Sync {
    fn connect(&self) -> ClientFuture<'_, ()>;
    fn close(&self) -> ClientFuture<'_, ()>;
    fn request(
        &self,
        pattern: Value,
        data: Value,
        metadata: PacketMetadata,
    ) -> ClientFuture<'_, ResponseStream>;
    fn emit(&self, pattern: Value, data: Value, metadata: PacketMetadata) -> ClientFuture<'_, ()>;
    fn send(&self, pattern: Value, data: Value) -> ClientFuture<'_, Value> {
        Box::pin(async move {
            let mut stream = self.request(pattern, data, PacketMetadata::new()).await?;
            let mut last = None;
            while let Some(result) = stream.next().await {
                last = Some(result?);
            }
            last.ok_or_else(|| RpcException::new("RPC completed without a response"))
        })
    }
}
