//! Source: nestjs-upstream/packages/microservices/client/client-grpc.ts.

use super::client_proxy::{ClientProxy, ClientResult, InMemoryClientProxy};
use crate::microservices::{GrpcOptions, ReadPacket, WritePacket};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GrpcClientProxy {
    pub options: GrpcOptions,
    inner: InMemoryClientProxy,
}

impl GrpcClientProxy {
    pub fn new(options: GrpcOptions) -> Self {
        Self {
            options,
            inner: InMemoryClientProxy::new(),
        }
    }

    pub fn is_connected(&self) -> bool {
        self.inner.is_connected()
    }
}

impl ClientProxy for GrpcClientProxy {
    fn connect(&mut self) -> ClientResult<()> {
        self.inner.connect()
    }

    fn close(&mut self) -> ClientResult<()> {
        self.inner.close()
    }

    fn send(&mut self, packet: ReadPacket<String>) -> ClientResult<WritePacket<String>> {
        self.inner.send(packet)
    }

    fn emit(&mut self, packet: ReadPacket<String>) -> ClientResult<()> {
        self.inner.emit(packet)
    }
}
