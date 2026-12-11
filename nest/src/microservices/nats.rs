//! NATS transport skeleton for upstream `client-nats.ts` and `server-nats.ts`.
//!
//! A future networked adapter can map this surface onto `async-nats` or another
//! NATS client once external dependencies are allowed.

use super::options::NatsOptions;
use super::packets::{PacketId, ReadPacket, WritePacket};
use super::serialization::{
    IncomingRequestDeserializer, IncomingRequestOptions, IncomingResponseDeserializer, WireValue,
    wire_value_from_json,
};
use super::transport_skeleton::define_transport_skeleton;
use std::collections::BTreeMap;

define_transport_skeleton!(NatsOptions, NatsClientProxy, NatsServer);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NatsRecord {
    pub data: WireValue,
    pub headers: Option<WireValue>,
}

impl NatsRecord {
    pub fn builder(data: WireValue) -> NatsRecordBuilder {
        NatsRecordBuilder::new(data)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NatsRecordBuilder {
    data: WireValue,
    headers: Option<WireValue>,
}

impl NatsRecordBuilder {
    pub fn new(data: WireValue) -> Self {
        Self {
            data,
            headers: None,
        }
    }

    pub fn set_headers(mut self, headers: WireValue) -> Self {
        self.headers = Some(headers);
        self
    }

    pub fn set_data(mut self, data: WireValue) -> Self {
        self.data = data;
        self
    }

    pub fn build(self) -> NatsRecord {
        NatsRecord {
            data: self.data,
            headers: self.headers,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NatsPacketData {
    Value(WireValue),
    Record(NatsRecord),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NatsPacket {
    pub pattern: Option<WireValue>,
    pub data: NatsPacketData,
    pub id: Option<PacketId>,
    pub headers: Option<WireValue>,
}

impl NatsPacket {
    pub fn new(data: WireValue) -> Self {
        Self {
            pattern: None,
            data: NatsPacketData::Value(data),
            id: None,
            headers: None,
        }
    }

    pub fn from_record(record: NatsRecord) -> Self {
        Self {
            pattern: None,
            data: NatsPacketData::Record(record),
            id: None,
            headers: None,
        }
    }

    pub fn with_headers(mut self, headers: WireValue) -> Self {
        self.headers = Some(headers);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SerializedNatsRecord {
    pub data: Vec<u8>,
    pub headers: Option<WireValue>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NatsRecordSerializer;

impl NatsRecordSerializer {
    pub fn serialize(&self, packet: NatsPacket) -> SerializedNatsRecord {
        let (data, headers) = match packet.data {
            NatsPacketData::Record(record) => (record.data, record.headers),
            NatsPacketData::Value(data) => (data, packet.headers.clone()),
        };

        let encoded_packet =
            nats_packet_to_wire_value(packet.pattern, data, packet.id, packet.headers);

        SerializedNatsRecord {
            data: encoded_packet.to_json_bytes(),
            headers,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NatsRequestJsonDeserializer;

impl NatsRequestJsonDeserializer {
    pub fn deserialize(
        &self,
        value: &[u8],
        options: Option<&IncomingRequestOptions>,
    ) -> Result<ReadPacket<WireValue, WireValue>, serde_json::Error> {
        let decoded_request = serde_json::from_slice::<serde_json::Value>(value)?;
        Ok(self.deserialize_decoded(wire_value_from_json(decoded_request), options))
    }

    pub fn deserialize_decoded(
        &self,
        value: WireValue,
        options: Option<&IncomingRequestOptions>,
    ) -> ReadPacket<WireValue, WireValue> {
        IncomingRequestDeserializer.deserialize_value(value, options)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NatsResponseJsonDeserializer;

impl NatsResponseJsonDeserializer {
    pub fn deserialize(
        &self,
        value: &[u8],
    ) -> Result<WritePacket<WireValue, WireValue>, serde_json::Error> {
        let decoded_response = serde_json::from_slice::<serde_json::Value>(value)?;
        Ok(self.deserialize_decoded(wire_value_from_json(decoded_response)))
    }

    pub fn deserialize_decoded(&self, value: WireValue) -> WritePacket<WireValue, WireValue> {
        IncomingResponseDeserializer.deserialize_value(value)
    }
}

fn nats_packet_to_wire_value(
    pattern: Option<WireValue>,
    data: WireValue,
    id: Option<PacketId>,
    headers: Option<WireValue>,
) -> WireValue {
    let mut values = BTreeMap::new();
    if let Some(pattern) = pattern {
        values.insert("pattern".to_owned(), pattern);
    }
    values.insert("data".to_owned(), data);
    if let Some(id) = id {
        values.insert("id".to_owned(), WireValue::String(id.0));
    }
    if let Some(headers) = headers {
        values.insert("headers".to_owned(), headers);
    }
    WireValue::Object(values)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServersChangedEvent {
    pub added: Vec<String>,
    pub deleted: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NatsStatus {
    Disconnected,
    Reconnecting,
    Connected,
}

impl NatsStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disconnected => "disconnected",
            Self::Reconnecting => "reconnecting",
            Self::Connected => "connected",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NatsEventsMap {
    Disconnect,
    Reconnect,
    Update,
}

impl NatsEventsMap {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disconnect => "disconnect",
            Self::Reconnect => "reconnect",
            Self::Update => "update",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NatsContext<Headers> {
    args: (String, Headers),
}

impl<Headers> NatsContext<Headers> {
    pub fn new(subject: impl Into<String>, headers: Headers) -> Self {
        Self {
            args: (subject.into(), headers),
        }
    }

    pub fn get_subject(&self) -> &str {
        &self.args.0
    }

    pub fn get_headers(&self) -> &Headers {
        &self.args.1
    }

    pub fn get_args(&self) -> &(String, Headers) {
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
    fn nats_client_and_server_use_typed_options_and_shared_contracts() {
        let options = NatsOptions {
            servers: vec!["nats://localhost:4222".to_owned()],
            queue: Some("workers".to_owned()),
            ..NatsOptions::default()
        };
        let mut client = NatsClientProxy::new(options.clone());
        let mut server = NatsServer::new(options);

        assert_eq!(NatsOptions::TRANSPORT, Transport::Nats);
        client.connect().unwrap();
        assert!(
            client
                .emit(ReadPacket::new(
                    MicroservicePattern::from("event"),
                    "payload".to_owned(),
                ))
                .is_ok()
        );

        server.add_handler(
            MicroservicePattern::from("event"),
            Box::new(|packet: ReadPacket<String>| WritePacket::response(packet.data)),
        );

        let response = server
            .handle(ReadPacket::new(
                MicroservicePattern::from("event"),
                "payload".to_owned(),
            ))
            .unwrap();

        assert_eq!(response.response, Some("payload".to_owned()));
    }

    #[test]
    fn nats_status_and_event_values_match_upstream() {
        assert_eq!(NatsStatus::Disconnected.as_str(), "disconnected");
        assert_eq!(NatsStatus::Reconnecting.as_str(), "reconnecting");
        assert_eq!(NatsStatus::Connected.as_str(), "connected");
        assert_eq!(NatsEventsMap::Disconnect.as_str(), "disconnect");
        assert_eq!(NatsEventsMap::Reconnect.as_str(), "reconnect");
        assert_eq!(NatsEventsMap::Update.as_str(), "update");
    }

    #[test]
    fn nats_context_accessors_match_tuple_positions() {
        let context = NatsContext::new("subject", "headers");

        assert_eq!(context.get_subject(), "subject");
        assert_eq!(context.get_headers(), &"headers");
    }

    #[test]
    fn servers_changed_event_matches_upstream_shape() {
        let event = ServersChangedEvent {
            added: vec!["nats://a".to_owned()],
            deleted: vec!["nats://b".to_owned()],
        };

        assert_eq!(event.added, ["nats://a"]);
        assert_eq!(event.deleted, ["nats://b"]);
    }

    #[test]
    fn nats_record_serializer_encodes_packet_data_and_returns_record_headers() {
        let serializer = NatsRecordSerializer;
        let headers = WireValue::object([("x", WireValue::from("1"))]);
        let record = NatsRecord::builder(WireValue::from("payload"))
            .set_headers(headers.clone())
            .build();
        let mut packet = NatsPacket::from_record(record);
        packet.pattern = Some(WireValue::from("subject"));
        packet.id = Some(PacketId::new("1"));

        assert_eq!(
            serializer.serialize(packet),
            SerializedNatsRecord {
                data: br#"{"data":"payload","id":"1","pattern":"subject"}"#.to_vec(),
                headers: Some(headers),
            }
        );
    }

    #[test]
    fn nats_request_json_deserializer_decodes_bytes_then_uses_incoming_request_deserializer() {
        let deserializer = NatsRequestJsonDeserializer;
        let external = br#"{"array":[1,2,3]}"#;

        assert_eq!(
            deserializer
                .deserialize(external, Some(&IncomingRequestOptions::channel("test")))
                .unwrap(),
            ReadPacket::new(
                WireValue::from("test"),
                WireValue::object([(
                    "array",
                    WireValue::Array(vec![
                        WireValue::from(1),
                        WireValue::from(2),
                        WireValue::from(3),
                    ]),
                )])
            )
        );

        assert_eq!(
            deserializer
                .deserialize(br#"{"id":"1","pattern":"p","data":[]}"#, None)
                .unwrap(),
            ReadPacket::new(WireValue::from("p"), WireValue::Array(vec![])).with_id("1")
        );
    }

    #[test]
    fn nats_response_json_deserializer_decodes_bytes_then_uses_incoming_response_deserializer() {
        let deserializer = NatsResponseJsonDeserializer;

        assert_eq!(
            deserializer
                .deserialize(br#"{"id":"1","array":[1,2,3]}"#)
                .unwrap(),
            WritePacket {
                err: None,
                response: Some(WireValue::object([
                    (
                        "array",
                        WireValue::Array(vec![1.into(), 2.into(), 3.into()])
                    ),
                    ("id", WireValue::from("1")),
                ])),
                is_disposed: true,
                status: None,
                id: Some(PacketId::new("1")),
            }
        );

        assert_eq!(
            deserializer
                .deserialize(br#"{"id":"1","response":{},"isDisposed":true}"#)
                .unwrap(),
            WritePacket {
                err: None,
                response: Some(WireValue::object(Vec::<(&str, WireValue)>::new())),
                is_disposed: true,
                status: None,
                id: Some(PacketId::new("1")),
            }
        );
    }
}
