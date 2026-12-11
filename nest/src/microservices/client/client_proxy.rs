//! Source: nestjs-upstream/packages/microservices/client/client-proxy.ts.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

use super::client_grpc::GrpcClientProxy;
use super::client_kafka::KafkaClientProxy;
use super::client_mqtt::MqttClientProxy;
use super::client_nats::NatsClientProxy;
use super::client_redis::RedisClientProxy;
use super::client_rmq::RmqClientProxy;
use super::client_tcp::TcpClientProxy;
use crate::microservices::packets::{InvalidMessageException, PacketId, ReadPacket, WritePacket};
use crate::microservices::{CustomClientOptions, Transport};

pub type ClientResult<T> = Result<T, String>;

static NEXT_PACKET_ID: AtomicU64 = AtomicU64::new(1);

pub trait ClientProxy {
    fn connect(&mut self) -> ClientResult<()>;
    fn close(&mut self) -> ClientResult<()>;
    fn send(&mut self, packet: ReadPacket<String>) -> ClientResult<WritePacket<String>>;
    fn emit(&mut self, packet: ReadPacket<String>) -> ClientResult<()>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientObserverSignal<T, E = T> {
    Next(Option<T>),
    Error(E),
    Complete,
}

pub fn create_observer_events<T, E>(packet: WritePacket<T, E>) -> Vec<ClientObserverSignal<T, E>> {
    match packet {
        WritePacket { err: Some(err), .. } => vec![ClientObserverSignal::Error(err)],
        WritePacket {
            response,
            is_disposed: true,
            ..
        } => {
            let mut events = Vec::new();
            if response.is_some() {
                events.push(ClientObserverSignal::Next(response));
            }
            events.push(ClientObserverSignal::Complete);
            events
        }
        WritePacket { response, .. } => vec![ClientObserverSignal::Next(response)],
    }
}

pub fn assign_packet_id<T, P>(mut packet: ReadPacket<T, P>) -> ReadPacket<T, P> {
    let id = NEXT_PACKET_ID.fetch_add(1, Ordering::Relaxed);
    packet.id = Some(PacketId::new(format!("{id:x}")));
    packet
}

pub fn read_packet_from_parts<T, P>(
    pattern: Option<P>,
    data: Option<T>,
) -> Result<ReadPacket<T, P>, InvalidMessageException> {
    match (pattern, data) {
        (Some(pattern), Some(data)) => Ok(ReadPacket::new(pattern, data)),
        _ => Err(InvalidMessageException::new()),
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DistinctStatusReplay<S> {
    last: Option<S>,
    emitted: Vec<S>,
}

impl<S> DistinctStatusReplay<S>
where
    S: Clone + PartialEq,
{
    pub fn new() -> Self {
        Self {
            last: None,
            emitted: Vec::new(),
        }
    }

    pub fn next(&mut self, status: S) {
        if self.last.as_ref() == Some(&status) {
            return;
        }
        self.last = Some(status.clone());
        self.emitted.push(status);
    }

    pub fn latest(&self) -> Option<&S> {
        self.last.as_ref()
    }

    pub fn emitted(&self) -> &[S] {
        &self.emitted
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InMemoryClientProxy {
    connected: bool,
    sent: Vec<ReadPacket<String>>,
    emitted: Vec<ReadPacket<String>>,
    status: DistinctStatusReplay<String>,
}

impl InMemoryClientProxy {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_connected(&self) -> bool {
        self.connected
    }

    pub fn sent(&self) -> &[ReadPacket<String>] {
        &self.sent
    }

    pub fn emitted(&self) -> &[ReadPacket<String>] {
        &self.emitted
    }

    pub fn status(&self) -> &DistinctStatusReplay<String> {
        &self.status
    }
}

impl ClientProxy for InMemoryClientProxy {
    fn connect(&mut self) -> ClientResult<()> {
        self.connected = true;
        self.status.next("connected".to_owned());
        Ok(())
    }

    fn close(&mut self) -> ClientResult<()> {
        self.connected = false;
        self.status.next("closed".to_owned());
        Ok(())
    }

    fn send(&mut self, packet: ReadPacket<String>) -> ClientResult<WritePacket<String>> {
        if !self.connected {
            return Err("client proxy is not connected".to_owned());
        }

        self.sent.push(packet);
        Ok(WritePacket::response("ack".to_owned()))
    }

    fn emit(&mut self, packet: ReadPacket<String>) -> ClientResult<()> {
        if !self.connected {
            return Err("client proxy is not connected".to_owned());
        }

        self.emitted.push(packet);
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomClientProxy {
    pub custom_class: String,
    pub options: BTreeMap<String, String>,
    inner: InMemoryClientProxy,
}

impl CustomClientProxy {
    pub fn new(options: CustomClientOptions) -> Self {
        Self {
            custom_class: options.custom_class,
            options: options.options,
            inner: InMemoryClientProxy::new(),
        }
    }

    pub fn is_connected(&self) -> bool {
        self.inner.is_connected()
    }
}

impl ClientProxy for CustomClientProxy {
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientProxyInstance {
    Tcp(TcpClientProxy),
    Redis(RedisClientProxy),
    Nats(NatsClientProxy),
    Mqtt(MqttClientProxy),
    Grpc(GrpcClientProxy),
    Rmq(RmqClientProxy),
    Kafka(KafkaClientProxy),
    Custom(CustomClientProxy),
}

impl ClientProxyInstance {
    pub fn transport(&self) -> Option<Transport> {
        match self {
            Self::Tcp(_) => Some(Transport::Tcp),
            Self::Redis(_) => Some(Transport::Redis),
            Self::Nats(_) => Some(Transport::Nats),
            Self::Mqtt(_) => Some(Transport::Mqtt),
            Self::Grpc(_) => Some(Transport::Grpc),
            Self::Rmq(_) => Some(Transport::Rmq),
            Self::Kafka(_) => Some(Transport::Kafka),
            Self::Custom(_) => None,
        }
    }

    pub fn kind(&self) -> &'static str {
        match self {
            Self::Tcp(_) => "tcp",
            Self::Redis(_) => "redis",
            Self::Nats(_) => "nats",
            Self::Mqtt(_) => "mqtt",
            Self::Grpc(_) => "grpc",
            Self::Rmq(_) => "rmq",
            Self::Kafka(_) => "kafka",
            Self::Custom(_) => "custom",
        }
    }
}

impl ClientProxy for ClientProxyInstance {
    fn connect(&mut self) -> ClientResult<()> {
        match self {
            Self::Tcp(client) => client.connect(),
            Self::Redis(client) => client.connect(),
            Self::Nats(client) => client.connect(),
            Self::Mqtt(client) => client.connect(),
            Self::Grpc(client) => client.connect(),
            Self::Rmq(client) => client.connect(),
            Self::Kafka(client) => client.connect(),
            Self::Custom(client) => client.connect(),
        }
    }

    fn close(&mut self) -> ClientResult<()> {
        match self {
            Self::Tcp(client) => client.close(),
            Self::Redis(client) => client.close(),
            Self::Nats(client) => client.close(),
            Self::Mqtt(client) => client.close(),
            Self::Grpc(client) => client.close(),
            Self::Rmq(client) => client.close(),
            Self::Kafka(client) => client.close(),
            Self::Custom(client) => client.close(),
        }
    }

    fn send(&mut self, packet: ReadPacket<String>) -> ClientResult<WritePacket<String>> {
        match self {
            Self::Tcp(client) => client.send(packet),
            Self::Redis(client) => client.send(packet),
            Self::Nats(client) => client.send(packet),
            Self::Mqtt(client) => client.send(packet),
            Self::Grpc(client) => client.send(packet),
            Self::Rmq(client) => client.send(packet),
            Self::Kafka(client) => client.send(packet),
            Self::Custom(client) => client.send(packet),
        }
    }

    fn emit(&mut self, packet: ReadPacket<String>) -> ClientResult<()> {
        match self {
            Self::Tcp(client) => client.emit(packet),
            Self::Redis(client) => client.emit(packet),
            Self::Nats(client) => client.emit(packet),
            Self::Mqtt(client) => client.emit(packet),
            Self::Grpc(client) => client.emit(packet),
            Self::Rmq(client) => client.emit(packet),
            Self::Kafka(client) => client.emit(packet),
            Self::Custom(client) => client.emit(packet),
        }
    }
}
