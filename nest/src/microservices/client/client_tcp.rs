//! Source: nestjs-upstream/packages/microservices/client/client-tcp.ts.

use super::client_proxy::{ClientProxy, ClientResult, InMemoryClientProxy};
use crate::microservices::{ReadPacket, TcpOptions, WritePacket};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TcpClientProxy {
    pub options: TcpOptions,
    inner: InMemoryClientProxy,
}

impl TcpClientProxy {
    pub fn new(options: TcpOptions) -> Self {
        Self {
            options,
            inner: InMemoryClientProxy::new(),
        }
    }

    pub fn is_connected(&self) -> bool {
        self.inner.is_connected()
    }
}

impl ClientProxy for TcpClientProxy {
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
