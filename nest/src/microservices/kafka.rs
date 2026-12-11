//! Kafka transport skeleton for upstream `client-kafka.ts` and `server-kafka.ts`.
//!
//! A future networked adapter can map this surface onto `rdkafka` or another
//! Kafka client once external dependencies are allowed.

use super::options::KafkaOptions;
use super::packets::{PacketId, ReadPacket, WritePacket};
use super::rpc::{RpcException, RpcExceptionPayload};
use super::serialization::{IncomingRequestOptions, WireValue};
use super::transport_skeleton::define_transport_skeleton;
use crate::microservices::enums::KafkaHeaders;
use std::collections::BTreeMap;
use std::fmt;

define_transport_skeleton!(KafkaOptions, KafkaClientProxy, KafkaServer);

pub type KafkaHeadersMap = BTreeMap<String, WireValue>;
pub type KafkaAssignment = BTreeMap<String, Vec<i32>>;
pub type KafkaPreviousAssignment = BTreeMap<String, i32>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KafkaRequest {
    pub key: Option<WireValue>,
    pub value: WireValue,
    pub headers: KafkaHeadersMap,
}

impl KafkaRequest {
    pub fn new(value: WireValue) -> Self {
        Self {
            key: None,
            value,
            headers: KafkaHeadersMap::new(),
        }
    }

    pub fn with_key(mut self, key: WireValue) -> Self {
        self.key = Some(key);
        self
    }

    pub fn with_header(mut self, key: impl Into<String>, value: WireValue) -> Self {
        self.headers.insert(key.into(), value);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KafkaRequestInput {
    Value(WireValue),
    Message(KafkaRequest),
}

impl From<WireValue> for KafkaRequestInput {
    fn from(value: WireValue) -> Self {
        Self::Value(value)
    }
}

impl From<KafkaRequest> for KafkaRequestInput {
    fn from(value: KafkaRequest) -> Self {
        Self::Message(value)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KafkaRequestSerializer;

impl KafkaRequestSerializer {
    pub fn serialize(&self, value: impl Into<KafkaRequestInput>) -> KafkaRequest {
        match value.into() {
            KafkaRequestInput::Value(value) => KafkaRequest {
                key: None,
                value: self.encode(value),
                headers: KafkaHeadersMap::new(),
            },
            KafkaRequestInput::Message(mut message) => {
                message.value = self.encode(message.value);
                if let Some(key) = message.key.take() {
                    message.key = Some(if matches!(key, WireValue::Null | WireValue::Undefined) {
                        key
                    } else {
                        self.encode(key)
                    });
                }
                message
            }
        }
    }

    pub fn encode(&self, value: WireValue) -> WireValue {
        match value {
            WireValue::Undefined | WireValue::Null => WireValue::Null,
            WireValue::String(_) | WireValue::Binary(_) => value,
            WireValue::Number(value) => WireValue::String(value.to_string()),
            WireValue::Float(value) => WireValue::String(value),
            WireValue::Bool(value) => WireValue::String(value.to_string()),
            WireValue::Array(_) | WireValue::Object(_) => WireValue::String(value.to_json_string()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KafkaParser {
    keep_binary: bool,
}

impl KafkaParser {
    pub fn new(config: Option<KafkaParserConfig>) -> Self {
        Self {
            keep_binary: config.is_some_and(|config| config.keep_binary),
        }
    }

    pub fn parse(&self, data: KafkaRequest) -> KafkaRequest {
        let mut result = KafkaRequest {
            key: data.key.as_ref().map(|key| self.decode(key)),
            value: if self.keep_binary {
                data.value.clone()
            } else {
                self.decode(&data.value)
            },
            headers: KafkaHeadersMap::new(),
        };

        for (key, value) in &data.headers {
            result.headers.insert(key.clone(), self.decode(value));
        }

        result
    }

    pub fn decode(&self, value: &WireValue) -> WireValue {
        match value {
            WireValue::Undefined | WireValue::Null => WireValue::Null,
            WireValue::Binary(bytes) if bytes.first() == Some(&0) => {
                WireValue::Binary(bytes.clone())
            }
            WireValue::Binary(bytes) => decode_kafka_bytes(bytes),
            other => other.clone(),
        }
    }
}

impl Default for KafkaParser {
    fn default() -> Self {
        Self::new(None)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KafkaParserConfig {
    pub keep_binary: bool,
}

fn decode_kafka_bytes(bytes: &[u8]) -> WireValue {
    let text = String::from_utf8_lossy(bytes).into_owned();
    match text.chars().next() {
        Some('{') | Some('[') => serde_json::from_str::<serde_json::Value>(&text)
            .map(json_to_wire_value)
            .unwrap_or(WireValue::String(text)),
        _ => WireValue::String(text),
    }
}

fn json_to_wire_value(value: serde_json::Value) -> WireValue {
    match value {
        serde_json::Value::Null => WireValue::Null,
        serde_json::Value::Bool(value) => WireValue::Bool(value),
        serde_json::Value::Number(value) => value
            .as_i64()
            .map(WireValue::Number)
            .unwrap_or_else(|| WireValue::Float(value.to_string())),
        serde_json::Value::String(value) => WireValue::String(value),
        serde_json::Value::Array(values) => {
            WireValue::Array(values.into_iter().map(json_to_wire_value).collect())
        }
        serde_json::Value::Object(values) => WireValue::Object(
            values
                .into_iter()
                .map(|(key, value)| (key, json_to_wire_value(value)))
                .collect(),
        ),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KafkaLogLevel {
    Nothing = 0,
    Error = 1,
    Warn = 2,
    Info = 4,
    Debug = 5,
}

impl KafkaLogLevel {
    pub fn logger_method(self) -> &'static str {
        match self {
            Self::Error | Self::Nothing => "error",
            Self::Warn => "warn",
            Self::Info => "log",
            Self::Debug => "debug",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KafkaLoggerEntry {
    pub namespace: String,
    pub level: KafkaLogLevel,
    pub label: String,
    pub message: String,
    pub others: BTreeMap<String, WireValue>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KafkaLogCall {
    pub method: &'static str,
    pub message: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KafkaLogger;

impl KafkaLogger {
    pub fn log_call(&self, entry: KafkaLoggerEntry) -> KafkaLogCall {
        KafkaLogCall {
            method: entry.level.logger_method(),
            message: format!(
                "{} [{}] {} {}",
                entry.label,
                entry.namespace,
                entry.message,
                WireValue::Object(entry.others).to_json_string()
            ),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KafkaRequestDeserializer;

impl KafkaRequestDeserializer {
    pub fn deserialize(
        &self,
        data: KafkaRequest,
        options: Option<&IncomingRequestOptions>,
    ) -> ReadPacket<WireValue, WireValue> {
        self.map_to_schema(data, options)
    }

    pub fn map_to_schema(
        &self,
        data: KafkaRequest,
        options: Option<&IncomingRequestOptions>,
    ) -> ReadPacket<WireValue, WireValue> {
        match options.and_then(|options| options.channel.as_ref()) {
            Some(channel) => {
                let payload = if matches!(data.value, WireValue::Undefined | WireValue::Null) {
                    kafka_request_to_wire_value(data)
                } else {
                    data.value
                };
                ReadPacket::new(WireValue::String(channel.as_route_key()), payload)
            }
            None => ReadPacket::new(WireValue::Undefined, WireValue::Undefined),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KafkaResponseDeserializer;

impl KafkaResponseDeserializer {
    pub fn deserialize(&self, message: KafkaRequest) -> WritePacket<WireValue, WireValue> {
        let id = message
            .headers
            .get(KafkaHeaders::CorrelationId.as_str())
            .map(header_to_string)
            .unwrap_or_default();

        if let Some(err) = message.headers.get(KafkaHeaders::NestErr.as_str()) {
            return WritePacket {
                err: Some(err.clone()),
                response: None,
                is_disposed: true,
                status: None,
                id: Some(PacketId::new(id)),
            };
        }

        WritePacket {
            err: None,
            response: Some(message.value),
            is_disposed: message
                .headers
                .contains_key(KafkaHeaders::NestIsDisposed.as_str()),
            status: None,
            id: Some(PacketId::new(id)),
        }
    }
}

fn header_to_string(value: &WireValue) -> String {
    match value {
        WireValue::String(value) => value.clone(),
        WireValue::Number(value) => value.to_string(),
        WireValue::Float(value) => value.clone(),
        WireValue::Bool(value) => value.to_string(),
        WireValue::Binary(value) => String::from_utf8_lossy(value).into_owned(),
        WireValue::Null | WireValue::Undefined => String::new(),
        WireValue::Array(_) | WireValue::Object(_) => value.to_json_string(),
    }
}

fn kafka_request_to_wire_value(data: KafkaRequest) -> WireValue {
    let mut values = BTreeMap::new();
    if let Some(key) = data.key {
        values.insert("key".to_owned(), key);
    }
    values.insert("value".to_owned(), data.value);
    values.insert("headers".to_owned(), WireValue::Object(data.headers));
    WireValue::Object(values)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidKafkaClientTopicException {
    pub topic: Option<String>,
    pub message: String,
}

impl InvalidKafkaClientTopicException {
    pub fn new(topic: Option<impl Into<String>>) -> Self {
        let topic = topic.map(Into::into);
        Self {
            message: format!(
                "The client consumer did not subscribe to the corresponding reply topic ({}).",
                topic.as_deref().unwrap_or("undefined")
            ),
            topic,
        }
    }
}

impl fmt::Display for InvalidKafkaClientTopicException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for InvalidKafkaClientTopicException {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KafkaRetriableException {
    inner: RpcException,
}

impl KafkaRetriableException {
    pub fn new(error: impl Into<RpcExceptionPayload>) -> Self {
        Self {
            inner: RpcException::new(error),
        }
    }

    pub fn get_error(&self) -> &Self {
        self
    }

    pub fn rpc_exception(&self) -> &RpcException {
        &self.inner
    }
}

impl fmt::Display for KafkaRetriableException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(formatter)
    }
}

impl std::error::Error for KafkaRetriableException {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KafkaTopicPartition {
    pub topic: String,
    pub partition_id: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KafkaGroupMember {
    pub member_id: String,
    pub previous_assignment: KafkaPreviousAssignment,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KafkaGroup {
    pub members: Vec<KafkaGroupMember>,
    pub topics: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KafkaGroupMemberAssignment {
    pub member_id: String,
    pub member_assignment: KafkaMemberAssignment,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KafkaMemberAssignment {
    pub version: u8,
    pub assignment: KafkaAssignment,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KafkaMemberMetadata {
    pub version: u8,
    pub topics: Vec<String>,
    pub previous_assignment: KafkaPreviousAssignment,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KafkaGroupState {
    pub name: String,
    pub metadata: KafkaMemberMetadata,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KafkaReplyPartitionAssigner {
    pub name: &'static str,
    pub version: u8,
    previous_assignment: KafkaPreviousAssignment,
    topic_partitions: BTreeMap<String, Vec<i32>>,
}

impl KafkaReplyPartitionAssigner {
    pub fn new(topic_partitions: BTreeMap<String, Vec<i32>>) -> Self {
        Self {
            name: "NestReplyPartitionAssigner",
            version: 1,
            previous_assignment: KafkaPreviousAssignment::new(),
            topic_partitions,
        }
    }

    pub fn with_previous_assignment(mut self, assignment: KafkaPreviousAssignment) -> Self {
        self.previous_assignment = assignment;
        self
    }

    pub fn assign(&self, group: KafkaGroup) -> Vec<KafkaGroupMemberAssignment> {
        let mut assignment: BTreeMap<String, KafkaAssignment> = BTreeMap::new();
        let mut previous_assignment: BTreeMap<String, KafkaPreviousAssignment> = BTreeMap::new();
        let members_count = group.members.len();
        let mut sorted_member_ids: Vec<String> = group
            .members
            .iter()
            .map(|member| member.member_id.clone())
            .collect();
        sorted_member_ids.sort();

        for member in &group.members {
            if !member.previous_assignment.is_empty() {
                previous_assignment
                    .entry(member.member_id.clone())
                    .or_insert_with(|| member.previous_assignment.clone());
            }
        }

        let mut topics_partitions: Vec<KafkaTopicPartition> = group
            .topics
            .iter()
            .flat_map(|topic| {
                self.topic_partitions
                    .get(topic)
                    .into_iter()
                    .flatten()
                    .map(|partition_id| KafkaTopicPartition {
                        topic: topic.clone(),
                        partition_id: *partition_id,
                    })
            })
            .collect();

        for assignee in &sorted_member_ids {
            let member_assignment = assignment.entry(assignee.clone()).or_default();
            for topic in &group.topics {
                member_assignment.entry(topic.clone()).or_default();
                if let Some(first_partition) = previous_assignment
                    .get(assignee)
                    .and_then(|assignment| assignment.get(topic))
                {
                    member_assignment
                        .get_mut(topic)
                        .expect("topic was inserted")
                        .push(*first_partition);

                    if let Some(index) = topics_partitions.iter().position(|topic_partition| {
                        topic_partition.topic == *topic
                            && topic_partition.partition_id == *first_partition
                    }) {
                        topics_partitions.remove(index);
                    }
                }
            }
        }

        for assignee in &sorted_member_ids {
            for topic in &group.topics {
                let member_assignment = assignment.get_mut(assignee).expect("assignee exists");
                let needs_partition = member_assignment
                    .get(topic)
                    .is_some_and(|partitions| partitions.is_empty());
                if needs_partition
                    && let Some(index) = topics_partitions
                        .iter()
                        .position(|topic_partition| topic_partition.topic == *topic)
                {
                    let partition = topics_partitions[index].partition_id;
                    member_assignment
                        .get_mut(topic)
                        .expect("topic exists")
                        .push(partition);
                    topics_partitions.remove(index);
                }
            }
        }

        if members_count > 0 {
            for (index, topic_partition) in topics_partitions.into_iter().enumerate() {
                let assignee = &sorted_member_ids[index % members_count];
                assignment
                    .get_mut(assignee)
                    .expect("assignee exists")
                    .get_mut(&topic_partition.topic)
                    .expect("topic exists")
                    .push(topic_partition.partition_id);
            }
        }

        assignment
            .into_iter()
            .map(
                |(member_id, member_assignment)| KafkaGroupMemberAssignment {
                    member_id,
                    member_assignment: KafkaMemberAssignment {
                        version: self.version,
                        assignment: member_assignment,
                    },
                },
            )
            .collect()
    }

    pub fn protocol(&self, topics: Vec<String>) -> KafkaGroupState {
        KafkaGroupState {
            name: self.name.to_owned(),
            metadata: KafkaMemberMetadata {
                version: self.version,
                topics,
                previous_assignment: self.get_previous_assignment(),
            },
        }
    }

    pub fn get_previous_assignment(&self) -> KafkaPreviousAssignment {
        self.previous_assignment.clone()
    }

    pub fn decode_member(&self, member: KafkaGroupMember) -> KafkaGroupMember {
        member
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KafkaStatus {
    Disconnected,
    Connected,
    Crashed,
    Stopped,
    Rebalancing,
}

impl KafkaStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disconnected => "disconnected",
            Self::Connected => "connected",
            Self::Crashed => "crashed",
            Self::Stopped => "stopped",
            Self::Rebalancing => "rebalancing",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KafkaContext<Message, Consumer, Heartbeat, Producer> {
    args: (Message, i32, String, Consumer, Heartbeat, Producer),
}

impl<Message, Consumer, Heartbeat, Producer> KafkaContext<Message, Consumer, Heartbeat, Producer> {
    pub fn new(
        message: Message,
        partition: i32,
        topic: impl Into<String>,
        consumer: Consumer,
        heartbeat: Heartbeat,
        producer: Producer,
    ) -> Self {
        Self {
            args: (
                message,
                partition,
                topic.into(),
                consumer,
                heartbeat,
                producer,
            ),
        }
    }

    pub fn get_message(&self) -> &Message {
        &self.args.0
    }

    pub fn get_partition(&self) -> i32 {
        self.args.1
    }

    pub fn get_topic(&self) -> &str {
        &self.args.2
    }

    pub fn get_consumer(&self) -> &Consumer {
        &self.args.3
    }

    pub fn get_heartbeat(&self) -> &Heartbeat {
        &self.args.4
    }

    pub fn get_producer(&self) -> &Producer {
        &self.args.5
    }

    pub fn get_args(&self) -> &(Message, i32, String, Consumer, Heartbeat, Producer) {
        &self.args
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::microservices::{
        ClientProxy, MicroservicePattern, ReadPacket, Server, Transport, WritePacket,
    };

    #[test]
    fn kafka_client_and_server_use_typed_options_and_shared_contracts() {
        let options = KafkaOptions {
            client_id: Some("orders".to_owned()),
            brokers: vec!["localhost:9092".to_owned()],
            group_id: Some("workers".to_owned()),
            ..KafkaOptions::default()
        };
        let mut client = KafkaClientProxy::new(options.clone());
        let mut server = KafkaServer::new(options);

        assert_eq!(KafkaOptions::TRANSPORT, Transport::Kafka);
        client.connect().unwrap();
        assert!(
            client
                .send(ReadPacket::new(
                    MicroservicePattern::from("orders.created"),
                    "42".to_owned(),
                ))
                .is_ok()
        );

        server.add_handler(
            MicroservicePattern::from("orders.created"),
            Box::new(|packet: ReadPacket<String>| {
                WritePacket::response(format!("seen:{}", packet.data))
            }),
        );

        assert_eq!(
            server
                .handle(ReadPacket::new(
                    MicroservicePattern::from("orders.created"),
                    "42".to_owned(),
                ))
                .unwrap()
                .response,
            Some("seen:42".to_owned())
        );
    }

    #[test]
    fn kafka_status_values_match_upstream_events() {
        assert_eq!(KafkaStatus::Disconnected.as_str(), "disconnected");
        assert_eq!(KafkaStatus::Connected.as_str(), "connected");
        assert_eq!(KafkaStatus::Crashed.as_str(), "crashed");
        assert_eq!(KafkaStatus::Stopped.as_str(), "stopped");
        assert_eq!(KafkaStatus::Rebalancing.as_str(), "rebalancing");
    }

    #[test]
    fn kafka_context_accessors_match_tuple_positions() {
        let context =
            KafkaContext::new("message", 2, "orders", "consumer", "heartbeat", "producer");

        assert_eq!(context.get_message(), &"message");
        assert_eq!(context.get_partition(), 2);
        assert_eq!(context.get_topic(), "orders");
        assert_eq!(context.get_consumer(), &"consumer");
        assert_eq!(context.get_heartbeat(), &"heartbeat");
        assert_eq!(context.get_producer(), &"producer");
    }

    #[test]
    fn kafka_serializer_matches_upstream_encoding_rules() {
        let serializer = KafkaRequestSerializer;
        let mut object = BTreeMap::new();
        object.insert("prop".to_owned(), WireValue::from("value"));

        assert_eq!(
            serializer.serialize(WireValue::Object(object.clone())),
            KafkaRequest::new(WireValue::String("{\"prop\":\"value\"}".to_owned()))
        );
        assert_eq!(
            serializer.serialize(KafkaRequest {
                key: Some(WireValue::from(1)),
                value: WireValue::Bool(true),
                headers: KafkaHeadersMap::new(),
            }),
            KafkaRequest {
                key: Some(WireValue::String("1".to_owned())),
                value: WireValue::String("true".to_owned()),
                headers: KafkaHeadersMap::new(),
            }
        );
        assert_eq!(serializer.encode(WireValue::Undefined), WireValue::Null);
    }

    #[test]
    fn kafka_parser_decodes_buffers_without_mutating_input() {
        let parser = KafkaParser::default();
        let input = KafkaRequest::new(WireValue::Binary(br#"{"prop":"value"}"#.to_vec()))
            .with_key(WireValue::Binary(b"1".to_vec()))
            .with_header(
                KafkaHeaders::CorrelationId.as_str(),
                WireValue::Binary(b"correlation-id".to_vec()),
            );

        let parsed = parser.parse(input.clone());

        assert_eq!(
            parsed,
            KafkaRequest::new(WireValue::object([("prop", WireValue::from("value"))]))
                .with_key(WireValue::from("1"))
                .with_header(
                    KafkaHeaders::CorrelationId.as_str(),
                    WireValue::from("correlation-id")
                )
        );
        assert_eq!(
            input.value,
            WireValue::Binary(br#"{"prop":"value"}"#.to_vec())
        );
        assert_eq!(
            parser.decode(&WireValue::Binary(vec![0, 0, 0, 0, 1])),
            WireValue::Binary(vec![0, 0, 0, 0, 1])
        );
        assert_eq!(
            KafkaParser::new(Some(KafkaParserConfig { keep_binary: true }))
                .parse(KafkaRequest::new(WireValue::Binary(b"string".to_vec())))
                .value,
            WireValue::Binary(b"string".to_vec())
        );
    }

    #[test]
    fn kafka_logger_maps_levels_and_formats_like_upstream() {
        let call = KafkaLogger.log_call(KafkaLoggerEntry {
            namespace: "namespace".to_owned(),
            level: KafkaLogLevel::Error,
            label: "label".to_owned(),
            message: "message".to_owned(),
            others: BTreeMap::from([(
                "other".to_owned(),
                WireValue::object([("stuff", WireValue::from("here"))]),
            )]),
        });

        assert_eq!(call.method, "error");
        assert_eq!(
            call.message,
            "label [namespace] message {\"other\":{\"stuff\":\"here\"}}"
        );
        assert_eq!(KafkaLogLevel::Nothing.logger_method(), "error");
        assert_eq!(KafkaLogLevel::Warn.logger_method(), "warn");
        assert_eq!(KafkaLogLevel::Info.logger_method(), "log");
        assert_eq!(KafkaLogLevel::Debug.logger_method(), "debug");
    }

    #[test]
    fn kafka_reply_partition_assigner_matches_upstream_distribution() {
        let assigner = KafkaReplyPartitionAssigner::new(BTreeMap::from([
            ("topic-A".to_owned(), (0..14).collect()),
            ("topic-B".to_owned(), (0..5).collect()),
        ]));
        let group = KafkaGroup {
            members: vec![
                member("member-3", []),
                member("member-1", []),
                member("member-4", []),
                member("member-2", []),
            ],
            topics: vec!["topic-A".to_owned(), "topic-B".to_owned()],
        };

        let assignments = assigner.assign(group);

        assert_eq!(
            assignments,
            vec![
                assignment(
                    "member-1",
                    [("topic-A", vec![0, 4, 8, 12]), ("topic-B", vec![0])]
                ),
                assignment(
                    "member-2",
                    [("topic-A", vec![1, 5, 9, 13]), ("topic-B", vec![1])]
                ),
                assignment(
                    "member-3",
                    [("topic-A", vec![2, 6, 10]), ("topic-B", vec![2, 4])]
                ),
                assignment(
                    "member-4",
                    [("topic-A", vec![3, 7, 11]), ("topic-B", vec![3])]
                ),
            ]
        );
    }

    #[test]
    fn kafka_reply_partition_assigner_preserves_previous_first_partitions() {
        let assigner = KafkaReplyPartitionAssigner::new(BTreeMap::from([
            ("topic-A".to_owned(), (0..11).collect()),
            ("topic-B".to_owned(), (0..7).collect()),
        ]));
        let group = KafkaGroup {
            members: vec![
                member("member-3", [("topic-A", 0), ("topic-B", 0)]),
                member("member-1", [("topic-A", 1), ("topic-B", 1)]),
                member("member-4", [("topic-A", 2)]),
                member("member-2", []),
            ],
            topics: vec!["topic-A".to_owned(), "topic-B".to_owned()],
        };

        assert_eq!(
            assigner.assign(group),
            vec![
                assignment(
                    "member-1",
                    [("topic-A", vec![1, 4, 8]), ("topic-B", vec![1, 5])]
                ),
                assignment(
                    "member-2",
                    [("topic-A", vec![3, 5, 9]), ("topic-B", vec![2, 6])]
                ),
                assignment(
                    "member-3",
                    [("topic-A", vec![0, 6, 10]), ("topic-B", vec![0])]
                ),
                assignment(
                    "member-4",
                    [("topic-A", vec![2, 7]), ("topic-B", vec![3, 4])]
                ),
            ]
        );
    }

    #[test]
    fn kafka_reply_partition_assigner_protocol_uses_previous_assignment() {
        let assigner = KafkaReplyPartitionAssigner::new(BTreeMap::new()).with_previous_assignment(
            BTreeMap::from([("topic-A".to_owned(), 0), ("topic-B".to_owned(), 1)]),
        );

        assert_eq!(
            assigner.protocol(vec!["topic-A".to_owned(), "topic-B".to_owned()]),
            KafkaGroupState {
                name: "NestReplyPartitionAssigner".to_owned(),
                metadata: KafkaMemberMetadata {
                    version: 1,
                    topics: vec!["topic-A".to_owned(), "topic-B".to_owned()],
                    previous_assignment: BTreeMap::from([
                        ("topic-A".to_owned(), 0),
                        ("topic-B".to_owned(), 1),
                    ]),
                },
            }
        );
    }

    #[test]
    fn kafka_error_messages_and_retriable_exception_match_upstream() {
        assert_eq!(
            InvalidKafkaClientTopicException::new(Some("orders.reply")).to_string(),
            "The client consumer did not subscribe to the corresponding reply topic (orders.reply)."
        );
        assert_eq!(
            InvalidKafkaClientTopicException::new(None::<String>).to_string(),
            "The client consumer did not subscribe to the corresponding reply topic (undefined)."
        );

        let exception = KafkaRetriableException::new("retry me");
        assert_eq!(exception.to_string(), "retry me");
        assert!(std::ptr::eq(exception.get_error(), &exception));
    }

    fn member<const N: usize>(
        member_id: &str,
        previous_assignment: [(&str, i32); N],
    ) -> KafkaGroupMember {
        KafkaGroupMember {
            member_id: member_id.to_owned(),
            previous_assignment: previous_assignment
                .into_iter()
                .map(|(topic, partition)| (topic.to_owned(), partition))
                .collect(),
        }
    }

    fn assignment<const N: usize>(
        member_id: &str,
        assignment: [(&str, Vec<i32>); N],
    ) -> KafkaGroupMemberAssignment {
        KafkaGroupMemberAssignment {
            member_id: member_id.to_owned(),
            member_assignment: KafkaMemberAssignment {
                version: 1,
                assignment: assignment
                    .into_iter()
                    .map(|(topic, partitions)| (topic.to_owned(), partitions))
                    .collect(),
            },
        }
    }
}
