//! Source: nestjs-upstream/packages/microservices/client/client-redis.ts.

use super::client_proxy::{ClientProxy, ClientResult, InMemoryClientProxy};
use crate::microservices::{ReadPacket, RedisOptions, WritePacket};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RedisClientProxy {
    pub options: RedisOptions,
    inner: InMemoryClientProxy,
}

impl RedisClientProxy {
    pub fn new(options: RedisOptions) -> Self {
        Self {
            options,
            inner: InMemoryClientProxy::new(),
        }
    }

    pub fn is_connected(&self) -> bool {
        self.inner.is_connected()
    }
}

impl ClientProxy for RedisClientProxy {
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
