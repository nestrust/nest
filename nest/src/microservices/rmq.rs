//! RabbitMQ transport skeleton for upstream `client-rmq.ts` and `server-rmq.ts`.
//!
//! A future networked adapter can map this surface onto `lapin` or another AMQP
//! client once external dependencies are allowed.

use super::options::RmqOptions;
use super::packets::PacketId;
use super::serialization::WireValue;
use super::transport_skeleton::define_transport_skeleton;
use std::collections::BTreeMap;

define_transport_skeleton!(RmqOptions, RmqClientProxy, RmqServer);

pub type RmqRecordOptions = BTreeMap<String, WireValue>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RmqRecord {
    pub data: WireValue,
    pub options: Option<RmqRecordOptions>,
}

impl RmqRecord {
    pub fn builder(data: WireValue) -> RmqRecordBuilder {
        RmqRecordBuilder::new(data)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RmqRecordBuilder {
    data: WireValue,
    options: Option<RmqRecordOptions>,
}

impl RmqRecordBuilder {
    pub fn new(data: WireValue) -> Self {
        Self {
            data,
            options: None,
        }
    }

    pub fn set_options(mut self, options: RmqRecordOptions) -> Self {
        self.options = Some(options);
        self
    }

    pub fn set_data(mut self, data: WireValue) -> Self {
        self.data = data;
        self
    }

    pub fn build(self) -> RmqRecord {
        RmqRecord {
            data: self.data,
            options: self.options,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RmqPacketData {
    Value(WireValue),
    Record(RmqRecord),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RmqPacket {
    pub pattern: WireValue,
    pub data: RmqPacketData,
    pub id: Option<PacketId>,
}

impl RmqPacket {
    pub fn new(pattern: WireValue, data: WireValue) -> Self {
        Self {
            pattern,
            data: RmqPacketData::Value(data),
            id: None,
        }
    }

    pub fn from_record(pattern: WireValue, record: RmqRecord) -> Self {
        Self {
            pattern,
            data: RmqPacketData::Record(record),
            id: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SerializedRmqPacket {
    pub pattern: WireValue,
    pub data: WireValue,
    pub options: Option<RmqRecordOptions>,
    pub id: Option<PacketId>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RmqRecordSerializer;

impl RmqRecordSerializer {
    pub fn serialize(&self, packet: RmqPacket) -> SerializedRmqPacket {
        match packet.data {
            RmqPacketData::Record(record) => SerializedRmqPacket {
                pattern: packet.pattern,
                data: record.data,
                options: record.options,
                id: packet.id,
            },
            RmqPacketData::Value(data) => SerializedRmqPacket {
                pattern: packet.pattern,
                data,
                options: None,
                id: packet.id,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RmqStatus {
    Disconnected,
    Connected,
    Blocked,
    Unblocked,
}

impl RmqStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disconnected => "disconnected",
            Self::Connected => "connected",
            Self::Blocked => "blocked",
            Self::Unblocked => "unblocked",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RmqEventsMap {
    Error,
    Disconnect,
    Connect,
    Blocked,
    Unblocked,
}

impl RmqEventsMap {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Disconnect => "disconnect",
            Self::Connect => "connect",
            Self::Blocked => "blocked",
            Self::Unblocked => "unblocked",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RmqBlockedEvent {
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RmqContext<Message, Channel> {
    args: (Message, Channel, String),
}

impl<Message, Channel> RmqContext<Message, Channel> {
    pub fn new(message: Message, channel_ref: Channel, pattern: impl Into<String>) -> Self {
        Self {
            args: (message, channel_ref, pattern.into()),
        }
    }

    pub fn get_message(&self) -> &Message {
        &self.args.0
    }

    pub fn get_channel_ref(&self) -> &Channel {
        &self.args.1
    }

    pub fn get_pattern(&self) -> &str {
        &self.args.2
    }

    pub fn get_args(&self) -> &(Message, Channel, String) {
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
    fn rmq_client_and_server_use_typed_options_and_shared_contracts() {
        let options = RmqOptions {
            urls: vec!["amqp://localhost:5672".to_owned()],
            queue: Some("jobs".to_owned()),
            persistent: true,
            ..RmqOptions::default()
        };
        let mut client = RmqClientProxy::new(options.clone());
        let mut server = RmqServer::new(options);

        assert_eq!(RmqOptions::TRANSPORT, Transport::Rmq);
        client.connect().unwrap();
        assert!(
            client
                .emit(ReadPacket::new(
                    MicroservicePattern::from("jobs.created"),
                    "job-1".to_owned(),
                ))
                .is_ok()
        );

        server.add_handler(
            MicroservicePattern::from("jobs.created"),
            Box::new(|_| WritePacket::response("queued".to_owned())),
        );

        assert_eq!(
            server
                .handle(ReadPacket::new(
                    MicroservicePattern::from("jobs.created"),
                    String::new(),
                ))
                .unwrap()
                .response,
            Some("queued".to_owned())
        );
    }

    #[test]
    fn rmq_status_and_event_values_match_upstream() {
        assert_eq!(RmqStatus::Disconnected.as_str(), "disconnected");
        assert_eq!(RmqStatus::Connected.as_str(), "connected");
        assert_eq!(RmqStatus::Blocked.as_str(), "blocked");
        assert_eq!(RmqStatus::Unblocked.as_str(), "unblocked");
        assert_eq!(RmqEventsMap::Error.as_str(), "error");
        assert_eq!(RmqEventsMap::Disconnect.as_str(), "disconnect");
        assert_eq!(RmqEventsMap::Connect.as_str(), "connect");
        assert_eq!(RmqEventsMap::Blocked.as_str(), "blocked");
        assert_eq!(RmqEventsMap::Unblocked.as_str(), "unblocked");
    }

    #[test]
    fn rmq_context_accessors_match_tuple_positions() {
        let context = RmqContext::new("message", "channel", "pattern");

        assert_eq!(context.get_message(), &"message");
        assert_eq!(context.get_channel_ref(), &"channel");
        assert_eq!(context.get_pattern(), "pattern");
    }

    #[test]
    fn rmq_blocked_event_matches_upstream_shape() {
        let event = RmqBlockedEvent {
            reason: "flow control".to_owned(),
        };

        assert_eq!(event.reason, "flow control");
    }

    #[test]
    fn rmq_record_builder_and_serializer_replace_record_data_and_expose_options() {
        let serializer = RmqRecordSerializer;
        let options = BTreeMap::from([
            ("persistent".to_owned(), WireValue::Bool(true)),
            ("messageId".to_owned(), WireValue::from("1")),
        ]);
        let record = RmqRecord::builder(WireValue::from("payload"))
            .set_options(options.clone())
            .build();
        let mut packet = RmqPacket::from_record(WireValue::from("jobs.created"), record);
        packet.id = Some(PacketId::new("request-1"));

        assert_eq!(
            serializer.serialize(packet),
            SerializedRmqPacket {
                pattern: WireValue::from("jobs.created"),
                data: WireValue::from("payload"),
                options: Some(options),
                id: Some(PacketId::new("request-1")),
            }
        );
    }

    #[test]
    fn rmq_record_serializer_leaves_plain_packets_without_options() {
        let serializer = RmqRecordSerializer;

        assert_eq!(
            serializer.serialize(RmqPacket::new(
                WireValue::from("jobs.created"),
                WireValue::from("payload"),
            )),
            SerializedRmqPacket {
                pattern: WireValue::from("jobs.created"),
                data: WireValue::from("payload"),
                options: None,
                id: None,
            }
        );
    }
}
