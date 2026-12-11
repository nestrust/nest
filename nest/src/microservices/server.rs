//! Server abstraction for upstream `server/server.ts`.

pub mod server;
pub mod server_factory;
pub mod server_grpc;
pub mod server_kafka;
pub mod server_mqtt;
pub mod server_nats;
pub mod server_redis;
pub mod server_rmq;
pub mod server_tcp;

use std::collections::BTreeMap;

use super::Transport;
use super::grpc::GrpcServer;
use super::kafka::KafkaServer;
use super::mqtt::MqttServer;
use super::nats::NatsServer;
use super::options::MicroserviceOptions;
use super::packets::{ReadPacket, WritePacket};
use super::patterns::MicroservicePattern;
use super::redis::RedisServer;
use super::rmq::RmqServer;
use super::tcp::TcpServer;

pub trait MessageHandler {
    fn handle(&self, packet: ReadPacket<String>) -> WritePacket<String>;
}

impl<F> MessageHandler for F
where
    F: Fn(ReadPacket<String>) -> WritePacket<String>,
{
    fn handle(&self, packet: ReadPacket<String>) -> WritePacket<String> {
        self(packet)
    }
}

pub type BoxedMessageHandler = Box<dyn MessageHandler>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageHandlerMetadata {
    pub is_event_handler: bool,
    pub extras: BTreeMap<String, String>,
    pub next_count: usize,
}

struct HandlerRecord {
    handler: BoxedMessageHandler,
    metadata: MessageHandlerMetadata,
    next: Option<Box<HandlerRecord>>,
}

impl HandlerRecord {
    fn new(
        handler: BoxedMessageHandler,
        is_event_handler: bool,
        extras: BTreeMap<String, String>,
    ) -> Self {
        Self {
            handler,
            metadata: MessageHandlerMetadata {
                is_event_handler,
                extras,
                next_count: 0,
            },
            next: None,
        }
    }

    fn append(&mut self, record: HandlerRecord) {
        self.metadata.next_count += 1;
        match self.next.as_mut() {
            Some(next) => next.append(record),
            None => self.next = Some(Box::new(record)),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ServerState {
    listening: bool,
}

impl ServerState {
    pub fn is_listening(&self) -> bool {
        self.listening
    }
}

pub trait Server {
    fn listen(&mut self) -> Result<(), String>;
    fn close(&mut self) -> Result<(), String>;
    fn add_handler(&mut self, pattern: MicroservicePattern, handler: BoxedMessageHandler);
    fn handle(&self, packet: ReadPacket<String>) -> Option<WritePacket<String>>;
    fn state(&self) -> ServerState;
}

#[derive(Default)]
pub struct RoutingServer {
    state: ServerState,
    handlers: BTreeMap<String, HandlerRecord>,
}

impl RoutingServer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn handler_count(&self) -> usize {
        self.handlers.len()
    }

    pub fn add_handler_with_options(
        &mut self,
        pattern: MicroservicePattern,
        handler: BoxedMessageHandler,
        is_event_handler: bool,
        extras: BTreeMap<String, String>,
    ) {
        let route = pattern.as_route_key();
        let record = HandlerRecord::new(handler, is_event_handler, extras);

        if is_event_handler && self.handlers.contains_key(&route) {
            self.handlers
                .get_mut(&route)
                .expect("handler exists after contains_key")
                .append(record);
            return;
        }

        self.handlers.insert(route, record);
    }

    pub fn add_event_handler(
        &mut self,
        pattern: MicroservicePattern,
        handler: BoxedMessageHandler,
    ) {
        self.add_handler_with_options(pattern, handler, true, BTreeMap::new());
    }

    pub fn get_handler_by_pattern(&self, pattern: &str) -> Option<&dyn MessageHandler> {
        let route = self.get_route_from_pattern(pattern);
        self.handlers
            .get(&route)
            .map(|record| record.handler.as_ref())
    }

    pub fn get_handler_metadata_by_pattern(
        &self,
        pattern: &MicroservicePattern,
    ) -> Option<&MessageHandlerMetadata> {
        self.handlers
            .get(&pattern.as_route_key())
            .map(|record| &record.metadata)
    }

    pub fn get_handlers(&self) -> Vec<&str> {
        self.handlers.keys().map(String::as_str).collect()
    }

    pub fn get_route_from_pattern(&self, pattern: &str) -> String {
        serde_json::from_str::<serde_json::Value>(pattern)
            .ok()
            .and_then(json_value_to_pattern)
            .map(|pattern| pattern.as_route_key())
            .unwrap_or_else(|| MicroservicePattern::from(pattern).as_route_key())
    }

    pub fn handle_event_chain(&self, packet: ReadPacket<String>) -> Vec<WritePacket<String>> {
        let Some(head) = self.handlers.get(&packet.pattern.as_route_key()) else {
            return Vec::new();
        };

        let mut responses = Vec::new();
        let mut current = Some(head);
        while let Some(record) = current {
            responses.push(record.handler.handle(packet.clone()));
            current = record.next.as_deref();
        }
        responses
    }
}

impl Server for RoutingServer {
    fn listen(&mut self) -> Result<(), String> {
        self.state.listening = true;
        Ok(())
    }

    fn close(&mut self) -> Result<(), String> {
        self.state.listening = false;
        Ok(())
    }

    fn add_handler(&mut self, pattern: MicroservicePattern, handler: BoxedMessageHandler) {
        self.add_handler_with_options(pattern, handler, false, BTreeMap::new());
    }

    fn handle(&self, packet: ReadPacket<String>) -> Option<WritePacket<String>> {
        self.handlers
            .get(&packet.pattern.as_route_key())
            .map(|record| record.handler.handle(packet))
    }

    fn state(&self) -> ServerState {
        self.state
    }
}

pub enum ServerInstance {
    Tcp(TcpServer),
    Redis(RedisServer),
    Nats(NatsServer),
    Mqtt(MqttServer),
    Grpc(GrpcServer),
    Rmq(RmqServer),
    Kafka(KafkaServer),
}

impl ServerInstance {
    pub fn transport(&self) -> Transport {
        match self {
            Self::Tcp(_) => Transport::Tcp,
            Self::Redis(_) => Transport::Redis,
            Self::Nats(_) => Transport::Nats,
            Self::Mqtt(_) => Transport::Mqtt,
            Self::Grpc(_) => Transport::Grpc,
            Self::Rmq(_) => Transport::Rmq,
            Self::Kafka(_) => Transport::Kafka,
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
        }
    }
}

impl Server for ServerInstance {
    fn listen(&mut self) -> Result<(), String> {
        match self {
            Self::Tcp(server) => server.listen(),
            Self::Redis(server) => server.listen(),
            Self::Nats(server) => server.listen(),
            Self::Mqtt(server) => server.listen(),
            Self::Grpc(server) => server.listen(),
            Self::Rmq(server) => server.listen(),
            Self::Kafka(server) => server.listen(),
        }
    }

    fn close(&mut self) -> Result<(), String> {
        match self {
            Self::Tcp(server) => server.close(),
            Self::Redis(server) => server.close(),
            Self::Nats(server) => server.close(),
            Self::Mqtt(server) => server.close(),
            Self::Grpc(server) => server.close(),
            Self::Rmq(server) => server.close(),
            Self::Kafka(server) => server.close(),
        }
    }

    fn add_handler(&mut self, pattern: MicroservicePattern, handler: BoxedMessageHandler) {
        match self {
            Self::Tcp(server) => server.add_handler(pattern, handler),
            Self::Redis(server) => server.add_handler(pattern, handler),
            Self::Nats(server) => server.add_handler(pattern, handler),
            Self::Mqtt(server) => server.add_handler(pattern, handler),
            Self::Grpc(server) => server.add_handler(pattern, handler),
            Self::Rmq(server) => server.add_handler(pattern, handler),
            Self::Kafka(server) => server.add_handler(pattern, handler),
        }
    }

    fn handle(&self, packet: ReadPacket<String>) -> Option<WritePacket<String>> {
        match self {
            Self::Tcp(server) => server.handle(packet),
            Self::Redis(server) => server.handle(packet),
            Self::Nats(server) => server.handle(packet),
            Self::Mqtt(server) => server.handle(packet),
            Self::Grpc(server) => server.handle(packet),
            Self::Rmq(server) => server.handle(packet),
            Self::Kafka(server) => server.handle(packet),
        }
    }

    fn state(&self) -> ServerState {
        match self {
            Self::Tcp(server) => server.state(),
            Self::Redis(server) => server.state(),
            Self::Nats(server) => server.state(),
            Self::Mqtt(server) => server.state(),
            Self::Grpc(server) => server.state(),
            Self::Rmq(server) => server.state(),
            Self::Kafka(server) => server.state(),
        }
    }
}

pub fn collect_stream_response_packets<T, E>(
    stream: impl IntoIterator<Item = Result<T, E>>,
) -> Vec<WritePacket<T, E>> {
    let mut data_queue = Vec::new();

    for item in stream {
        match item {
            Ok(response) => data_queue.push(WritePacket::response(response)),
            Err(err) => {
                data_queue.push(WritePacket::error(err));
                break;
            }
        }
    }

    if let Some(packet) = data_queue.last_mut() {
        packet.is_disposed = true;
    } else {
        data_queue.push(WritePacket {
            err: None,
            response: None,
            is_disposed: true,
            status: None,
            id: None,
        });
    }

    data_queue
}

fn json_value_to_pattern(value: serde_json::Value) -> Option<MicroservicePattern> {
    match value {
        serde_json::Value::String(value) => Some(MicroservicePattern::from(value)),
        serde_json::Value::Number(value) => value.as_i64().map(MicroservicePattern::from),
        serde_json::Value::Object(values) => {
            let mut pattern = BTreeMap::new();
            for (key, value) in values {
                pattern.insert(key, json_value_to_pattern(value)?);
            }
            Some(MicroservicePattern::Object(pattern))
        }
        _ => None,
    }
}

pub struct ServerFactory;

impl ServerFactory {
    pub fn create(microservice_options: MicroserviceOptions) -> ServerInstance {
        match microservice_options {
            MicroserviceOptions::Redis(options) => ServerInstance::Redis(RedisServer::new(options)),
            MicroserviceOptions::Nats(options) => ServerInstance::Nats(NatsServer::new(options)),
            MicroserviceOptions::Mqtt(options) => ServerInstance::Mqtt(MqttServer::new(options)),
            MicroserviceOptions::Grpc(options) => ServerInstance::Grpc(GrpcServer::new(options)),
            MicroserviceOptions::Kafka(options) => ServerInstance::Kafka(KafkaServer::new(options)),
            MicroserviceOptions::Rmq(options) => ServerInstance::Rmq(RmqServer::new(options)),
            MicroserviceOptions::Tcp(options) => ServerInstance::Tcp(TcpServer::new(options)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::microservices::{
        GrpcOptions, KafkaOptions, MqttOptions, NatsOptions, RedisOptions, RmqOptions, TcpOptions,
    };

    #[test]
    fn routing_server_registers_and_invokes_handlers_by_pattern() {
        let mut server = RoutingServer::new();
        server.add_handler(
            MicroservicePattern::from("sum"),
            Box::new(|packet: ReadPacket<String>| WritePacket::response(packet.data)),
        );

        let response = server
            .handle(ReadPacket::new(
                MicroservicePattern::from("sum"),
                "1,2".to_owned(),
            ))
            .unwrap();

        assert_eq!(response.response, Some("1,2".to_owned()));
        assert_eq!(server.handler_count(), 1);
    }

    #[test]
    fn routing_server_appends_event_handlers_for_the_same_pattern() {
        let mut server = RoutingServer::new();
        let pattern = MicroservicePattern::from("event");
        server.add_event_handler(
            pattern.clone(),
            Box::new(|packet: ReadPacket<String>| {
                WritePacket::<String, String>::response(format!("first:{}", packet.data))
            }),
        );
        server.add_event_handler(
            pattern.clone(),
            Box::new(|packet: ReadPacket<String>| {
                WritePacket::<String, String>::response(format!("second:{}", packet.data))
            }),
        );

        let responses =
            server.handle_event_chain(ReadPacket::new(pattern.clone(), "payload".to_owned()));

        assert_eq!(
            responses
                .into_iter()
                .map(|packet| packet.response.unwrap())
                .collect::<Vec<_>>(),
            vec!["first:payload".to_owned(), "second:payload".to_owned()]
        );
        assert_eq!(
            server
                .get_handler_metadata_by_pattern(&pattern)
                .unwrap()
                .next_count,
            1
        );
    }

    #[test]
    fn routing_server_get_handler_by_pattern_parses_json_pattern_strings() {
        let mut server = RoutingServer::new();
        let pattern = MicroservicePattern::Object(BTreeMap::from([(
            "test".to_owned(),
            MicroservicePattern::from("test pattern"),
        )]));
        server.add_handler(
            pattern,
            Box::new(|_| WritePacket::<String, String>::response("ok".to_owned())),
        );

        assert!(
            server
                .get_handler_by_pattern(r#"{"test":"test pattern"}"#)
                .is_some()
        );
        assert!(server.get_handler_by_pattern("missing").is_none());
    }

    #[test]
    fn collect_stream_response_packets_marks_the_final_response_or_error_disposed() {
        assert_eq!(
            collect_stream_response_packets::<_, String>([Ok("test".to_owned())]),
            vec![WritePacket::<_, String>::response("test".to_owned()).disposed()]
        );
        assert_eq!(
            collect_stream_response_packets::<String, _>([Err("boom".to_owned())]),
            vec![WritePacket::<String, _>::error("boom".to_owned()).disposed()]
        );
        assert_eq!(
            collect_stream_response_packets(Vec::<Result<String, String>>::new()),
            vec![WritePacket::<String, String> {
                err: None,
                response: None,
                is_disposed: true,
                status: None,
                id: None,
            }]
        );
    }

    #[test]
    fn server_state_tracks_listen_and_close() {
        let mut server = RoutingServer::new();

        assert!(!server.state().is_listening());
        server.listen().unwrap();
        assert!(server.state().is_listening());
        server.close().unwrap();
        assert!(!server.state().is_listening());
    }

    #[test]
    fn server_factory_selects_transport_servers_and_defaults_to_tcp() {
        assert!(matches!(
            ServerFactory::create(MicroserviceOptions::default()),
            ServerInstance::Tcp(_)
        ));
        assert!(matches!(
            ServerFactory::create(MicroserviceOptions::Redis(RedisOptions::default())),
            ServerInstance::Redis(_)
        ));
        assert!(matches!(
            ServerFactory::create(MicroserviceOptions::Nats(NatsOptions::default())),
            ServerInstance::Nats(_)
        ));
        assert!(matches!(
            ServerFactory::create(MicroserviceOptions::Mqtt(MqttOptions::default())),
            ServerInstance::Mqtt(_)
        ));
        assert!(matches!(
            ServerFactory::create(MicroserviceOptions::Grpc(GrpcOptions::default())),
            ServerInstance::Grpc(_)
        ));
        assert!(matches!(
            ServerFactory::create(MicroserviceOptions::Rmq(RmqOptions::default())),
            ServerInstance::Rmq(_)
        ));
        assert!(matches!(
            ServerFactory::create(MicroserviceOptions::Kafka(KafkaOptions::default())),
            ServerInstance::Kafka(_)
        ));
    }

    #[test]
    fn server_factory_instances_keep_server_contract() {
        let mut server = ServerFactory::create(MicroserviceOptions::Tcp(TcpOptions::default()));

        assert_eq!(server.transport(), Transport::Tcp);
        assert_eq!(server.kind(), "tcp");
        server.add_handler(
            MicroservicePattern::from("sum"),
            Box::new(|packet: ReadPacket<String>| WritePacket::response(packet.data)),
        );
        server.listen().unwrap();

        let response = server
            .handle(ReadPacket::new(
                MicroservicePattern::from("sum"),
                "1,2".to_owned(),
            ))
            .unwrap();

        assert!(server.state().is_listening());
        assert_eq!(response.response, Some("1,2".to_owned()));
    }
}
