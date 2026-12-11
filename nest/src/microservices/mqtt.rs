//! MQTT transport skeleton for upstream `client-mqtt.ts` and `server-mqtt.ts`.
//!
//! A future networked adapter can map this surface onto `rumqttc` or another
//! MQTT client once external dependencies are allowed.

use super::options::MqttOptions;
use super::packets::PacketId;
use super::serialization::WireValue;
use super::transport_skeleton::define_transport_skeleton;
use std::collections::BTreeMap;

define_transport_skeleton!(MqttOptions, MqttClientProxy, MqttServer);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MqttRecordOptions {
    pub qos: Option<u8>,
    pub retain: Option<bool>,
    pub dup: Option<bool>,
    pub properties: Option<BTreeMap<String, WireValue>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MqttRecord {
    pub data: WireValue,
    pub options: Option<MqttRecordOptions>,
}

impl MqttRecord {
    pub fn builder(data: WireValue) -> MqttRecordBuilder {
        MqttRecordBuilder::new(data)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MqttRecordBuilder {
    data: WireValue,
    options: Option<MqttRecordOptions>,
}

impl MqttRecordBuilder {
    pub fn new(data: WireValue) -> Self {
        Self {
            data,
            options: None,
        }
    }

    pub fn set_data(mut self, data: WireValue) -> Self {
        self.data = data;
        self
    }

    pub fn set_qos(mut self, qos: u8) -> Self {
        self.options.get_or_insert_with(Default::default).qos = Some(qos);
        self
    }

    pub fn set_retain(mut self, retain: bool) -> Self {
        self.options.get_or_insert_with(Default::default).retain = Some(retain);
        self
    }

    pub fn set_dup(mut self, dup: bool) -> Self {
        self.options.get_or_insert_with(Default::default).dup = Some(dup);
        self
    }

    pub fn set_properties(mut self, properties: BTreeMap<String, WireValue>) -> Self {
        self.options.get_or_insert_with(Default::default).properties = Some(properties);
        self
    }

    pub fn build(self) -> MqttRecord {
        MqttRecord {
            data: self.data,
            options: self.options,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MqttPacketData {
    Value(WireValue),
    Record(MqttRecord),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MqttPacket {
    pub pattern: WireValue,
    pub data: MqttPacketData,
    pub id: Option<PacketId>,
}

impl MqttPacket {
    pub fn new(pattern: WireValue, data: WireValue) -> Self {
        Self {
            pattern,
            data: MqttPacketData::Value(data),
            id: None,
        }
    }

    pub fn from_record(pattern: WireValue, record: MqttRecord) -> Self {
        Self {
            pattern,
            data: MqttPacketData::Record(record),
            id: None,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MqttRecordSerializer;

impl MqttRecordSerializer {
    pub fn serialize(&self, packet: MqttPacket) -> String {
        let data = match packet.data {
            MqttPacketData::Value(data) => data,
            MqttPacketData::Record(record) => record.data,
        };
        let mut values = BTreeMap::new();
        values.insert("pattern".to_owned(), packet.pattern);
        values.insert("data".to_owned(), data);
        if let Some(id) = packet.id {
            values.insert("id".to_owned(), WireValue::String(id.0));
        }
        WireValue::Object(values).to_json_string()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MqttStatus {
    Disconnected,
    Reconnecting,
    Connected,
    Closed,
}

impl MqttStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disconnected => "disconnected",
            Self::Reconnecting => "reconnecting",
            Self::Connected => "connected",
            Self::Closed => "closed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MqttEventsMap {
    Connect,
    Reconnect,
    Disconnect,
    Close,
    Offline,
    End,
    Error,
    PacketReceive,
    PacketSend,
}

impl MqttEventsMap {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Connect => "connect",
            Self::Reconnect => "reconnect",
            Self::Disconnect => "disconnect",
            Self::Close => "close",
            Self::Offline => "offline",
            Self::End => "end",
            Self::Error => "error",
            Self::PacketReceive => "packetreceive",
            Self::PacketSend => "packetsend",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MqttContext<Packet> {
    args: (String, Packet),
}

impl<Packet> MqttContext<Packet> {
    pub fn new(topic: impl Into<String>, packet: Packet) -> Self {
        Self {
            args: (topic.into(), packet),
        }
    }

    pub fn get_topic(&self) -> &str {
        &self.args.0
    }

    pub fn get_packet(&self) -> &Packet {
        &self.args.1
    }

    pub fn get_args(&self) -> &(String, Packet) {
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
    fn mqtt_client_and_server_use_typed_options_and_shared_contracts() {
        let options = MqttOptions {
            url: Some("mqtt://localhost:1883".to_owned()),
            qos: Some(1),
            ..MqttOptions::default()
        };
        let mut client = MqttClientProxy::new(options.clone());
        let mut server = MqttServer::new(options);

        assert_eq!(MqttOptions::TRANSPORT, Transport::Mqtt);
        client.connect().unwrap();
        assert!(
            client
                .send(ReadPacket::new(
                    MicroservicePattern::from("topic"),
                    "payload".to_owned(),
                ))
                .is_ok()
        );

        server.add_handler(
            MicroservicePattern::from("topic"),
            Box::new(|_| WritePacket::response("ok".to_owned())),
        );

        assert_eq!(
            server
                .handle(ReadPacket::new(
                    MicroservicePattern::from("topic"),
                    String::new(),
                ))
                .unwrap()
                .response,
            Some("ok".to_owned())
        );
    }

    #[test]
    fn mqtt_status_and_event_values_match_upstream() {
        assert_eq!(MqttStatus::Disconnected.as_str(), "disconnected");
        assert_eq!(MqttStatus::Reconnecting.as_str(), "reconnecting");
        assert_eq!(MqttStatus::Connected.as_str(), "connected");
        assert_eq!(MqttStatus::Closed.as_str(), "closed");
        assert_eq!(MqttEventsMap::Connect.as_str(), "connect");
        assert_eq!(MqttEventsMap::Reconnect.as_str(), "reconnect");
        assert_eq!(MqttEventsMap::Disconnect.as_str(), "disconnect");
        assert_eq!(MqttEventsMap::Close.as_str(), "close");
        assert_eq!(MqttEventsMap::Offline.as_str(), "offline");
        assert_eq!(MqttEventsMap::End.as_str(), "end");
        assert_eq!(MqttEventsMap::Error.as_str(), "error");
        assert_eq!(MqttEventsMap::PacketReceive.as_str(), "packetreceive");
        assert_eq!(MqttEventsMap::PacketSend.as_str(), "packetsend");
    }

    #[test]
    fn mqtt_context_accessors_match_tuple_positions() {
        let context = MqttContext::new("topic", "packet");

        assert_eq!(context.get_topic(), "topic");
        assert_eq!(context.get_packet(), &"packet");
    }

    #[test]
    fn mqtt_record_builder_and_serializer_replace_record_data_like_upstream() {
        let serializer = MqttRecordSerializer;
        let record = MqttRecord::builder(WireValue::from("payload"))
            .set_qos(1)
            .set_retain(true)
            .build();
        let mut packet = MqttPacket::from_record(WireValue::from("topic"), record);
        packet.id = Some(PacketId::new("1"));

        assert_eq!(
            serializer.serialize(packet),
            "{\"data\":\"payload\",\"id\":\"1\",\"pattern\":\"topic\"}"
        );
    }

    #[test]
    fn mqtt_record_builder_preserves_options() {
        let record = MqttRecord::builder(WireValue::from("payload"))
            .set_dup(true)
            .set_properties(BTreeMap::from([(
                "contentType".to_owned(),
                WireValue::from("application/json"),
            )]))
            .build();

        let options = record.options.unwrap();
        assert_eq!(options.dup, Some(true));
        assert_eq!(
            options.properties.unwrap().get("contentType"),
            Some(&WireValue::from("application/json"))
        );
    }
}
