//! Source: nestjs-upstream/packages/microservices/client/client-mqtt.ts.

use super::client_proxy::{ClientProxy, ClientResult, InMemoryClientProxy};
use crate::microservices::{MqttOptions, ReadPacket, WritePacket};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MqttClientProxy {
    pub options: MqttOptions,
    inner: InMemoryClientProxy,
}

impl MqttClientProxy {
    pub fn new(options: MqttOptions) -> Self {
        Self {
            options,
            inner: InMemoryClientProxy::new(),
        }
    }

    pub fn is_connected(&self) -> bool {
        self.inner.is_connected()
    }
}

impl ClientProxy for MqttClientProxy {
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
