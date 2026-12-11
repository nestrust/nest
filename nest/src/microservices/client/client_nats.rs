//! Source: nestjs-upstream/packages/microservices/client/client-nats.ts.

use super::client_proxy::{ClientProxy, ClientResult, InMemoryClientProxy};
use crate::microservices::{NatsOptions, ReadPacket, WritePacket};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NatsClientProxy {
    pub options: NatsOptions,
    inner: InMemoryClientProxy,
}

impl NatsClientProxy {
    pub fn new(options: NatsOptions) -> Self {
        Self {
            options,
            inner: InMemoryClientProxy::new(),
        }
    }

    pub fn is_connected(&self) -> bool {
        self.inner.is_connected()
    }
}

impl ClientProxy for NatsClientProxy {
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
