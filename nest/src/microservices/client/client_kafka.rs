//! Source: nestjs-upstream/packages/microservices/client/client-kafka.ts.

use super::client_proxy::{ClientProxy, ClientResult, InMemoryClientProxy};
use crate::microservices::{KafkaOptions, ReadPacket, WritePacket};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KafkaClientProxy {
    pub options: KafkaOptions,
    inner: InMemoryClientProxy,
}

impl KafkaClientProxy {
    pub fn new(options: KafkaOptions) -> Self {
        Self {
            options,
            inner: InMemoryClientProxy::new(),
        }
    }

    pub fn is_connected(&self) -> bool {
        self.inner.is_connected()
    }
}

impl ClientProxy for KafkaClientProxy {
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
