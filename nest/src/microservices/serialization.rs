//! Serializer/deserializer traits for upstream `serializers` and `deserializers`.

use std::collections::BTreeMap;

use super::packets::{PacketId, ReadPacket, WritePacket};
use super::patterns::MicroservicePattern;

pub type SerializationOptions = BTreeMap<String, String>;

pub trait Serializer<TInput, TOutput = TInput> {
    fn serialize(&self, value: TInput, options: Option<&SerializationOptions>) -> TOutput;
}

pub trait Deserializer<TInput, TOutput = TInput> {
    fn deserialize(&self, value: TInput, options: Option<&SerializationOptions>) -> TOutput;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SerializerRecord<S> {
    pub name: String,
    pub serializer: S,
    pub options: SerializationOptions,
}

impl<S> SerializerRecord<S> {
    pub fn builder(serializer: S) -> SerializerRecordBuilder<S> {
        SerializerRecordBuilder::new(serializer)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SerializerRecordBuilder<S> {
    name: String,
    serializer: S,
    options: SerializationOptions,
}

impl<S> SerializerRecordBuilder<S> {
    pub fn new(serializer: S) -> Self {
        Self {
            name: "default".to_owned(),
            serializer,
            options: SerializationOptions::new(),
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn option(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.options.insert(key.into(), value.into());
        self
    }

    pub fn options(mut self, options: SerializationOptions) -> Self {
        self.options = options;
        self
    }

    pub fn build(self) -> SerializerRecord<S> {
        SerializerRecord {
            name: self.name,
            serializer: self.serializer,
            options: self.options,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeserializerRecord<D> {
    pub name: String,
    pub deserializer: D,
    pub options: SerializationOptions,
}

impl<D> DeserializerRecord<D> {
    pub fn builder(deserializer: D) -> DeserializerRecordBuilder<D> {
        DeserializerRecordBuilder::new(deserializer)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeserializerRecordBuilder<D> {
    name: String,
    deserializer: D,
    options: SerializationOptions,
}

impl<D> DeserializerRecordBuilder<D> {
    pub fn new(deserializer: D) -> Self {
        Self {
            name: "default".to_owned(),
            deserializer,
            options: SerializationOptions::new(),
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn option(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.options.insert(key.into(), value.into());
        self
    }

    pub fn options(mut self, options: SerializationOptions) -> Self {
        self.options = options;
        self
    }

    pub fn build(self) -> DeserializerRecord<D> {
        DeserializerRecord {
            name: self.name,
            deserializer: self.deserializer,
            options: self.options,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct IdentitySerializer;

impl<T> Serializer<T, T> for IdentitySerializer {
    fn serialize(&self, value: T, _options: Option<&SerializationOptions>) -> T {
        value
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct IdentityDeserializer;

impl<T> Deserializer<T, T> for IdentityDeserializer {
    fn deserialize(&self, value: T, _options: Option<&SerializationOptions>) -> T {
        value
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct JsonishSerializer;

impl Serializer<ReadPacket<String>, String> for JsonishSerializer {
    fn serialize(
        &self,
        value: ReadPacket<String>,
        _options: Option<&SerializationOptions>,
    ) -> String {
        format!(
            "{{\"pattern\":\"{}\",\"data\":\"{}\",\"id\":{}}}",
            escape_jsonish(&value.pattern.as_route_key()),
            escape_jsonish(&value.data),
            value
                .id
                .as_ref()
                .map(|id| format!("\"{}\"", escape_jsonish(id.as_str())))
                .unwrap_or_else(|| "null".to_owned())
        )
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct JsonishDeserializer;

impl Deserializer<String, String> for JsonishDeserializer {
    fn deserialize(&self, value: String, _options: Option<&SerializationOptions>) -> String {
        value
    }
}

fn escape_jsonish(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WireValue {
    Undefined,
    Null,
    Bool(bool),
    Number(i64),
    Float(String),
    String(String),
    Binary(Vec<u8>),
    Array(Vec<WireValue>),
    Object(BTreeMap<String, WireValue>),
}

impl WireValue {
    pub fn object(values: impl IntoIterator<Item = (impl Into<String>, WireValue)>) -> Self {
        Self::Object(
            values
                .into_iter()
                .map(|(key, value)| (key.into(), value))
                .collect(),
        )
    }

    pub fn get(&self, key: &str) -> Option<&WireValue> {
        match self {
            Self::Object(values) => values.get(key),
            _ => None,
        }
    }

    pub fn has_key(&self, key: &str) -> bool {
        matches!(self, Self::Object(values) if values.contains_key(key))
    }

    pub fn is_js_falsy(&self) -> bool {
        match self {
            Self::Undefined | Self::Null | Self::Bool(false) | Self::Number(0) => true,
            Self::Float(value) => value.parse::<f64>().is_ok_and(|number| number == 0.0),
            Self::String(value) => value.is_empty(),
            _ => false,
        }
    }

    pub fn to_json_string(&self) -> String {
        let mut output = String::new();
        self.write_json(&mut output, false);
        output
    }

    pub fn to_json_bytes(&self) -> Vec<u8> {
        self.to_json_string().into_bytes()
    }

    fn write_json(&self, output: &mut String, in_array: bool) {
        match self {
            Self::Undefined if in_array => output.push_str("null"),
            Self::Undefined => output.push_str("undefined"),
            Self::Null => output.push_str("null"),
            Self::Bool(value) => output.push_str(if *value { "true" } else { "false" }),
            Self::Number(value) => output.push_str(&value.to_string()),
            Self::Float(value) => output.push_str(value),
            Self::String(value) => {
                output.push('"');
                output.push_str(&escape_jsonish(value));
                output.push('"');
            }
            Self::Binary(bytes) => {
                output.push_str("{\"type\":\"Buffer\",\"data\":[");
                for (index, byte) in bytes.iter().enumerate() {
                    if index > 0 {
                        output.push(',');
                    }
                    output.push_str(&byte.to_string());
                }
                output.push_str("]}");
            }
            Self::Array(values) => {
                output.push('[');
                for (index, value) in values.iter().enumerate() {
                    if index > 0 {
                        output.push(',');
                    }
                    value.write_json(output, true);
                }
                output.push(']');
            }
            Self::Object(values) => {
                output.push('{');
                let mut wrote_value = false;
                for (key, value) in values {
                    if matches!(value, Self::Undefined) {
                        continue;
                    }
                    if wrote_value {
                        output.push(',');
                    }
                    wrote_value = true;
                    output.push('"');
                    output.push_str(&escape_jsonish(key));
                    output.push_str("\":");
                    value.write_json(output, false);
                }
                output.push('}');
            }
        }
    }
}

pub fn wire_value_from_json(value: serde_json::Value) -> WireValue {
    match value {
        serde_json::Value::Null => WireValue::Null,
        serde_json::Value::Bool(value) => WireValue::Bool(value),
        serde_json::Value::Number(value) => value
            .as_i64()
            .map(WireValue::Number)
            .unwrap_or_else(|| WireValue::Float(value.to_string())),
        serde_json::Value::String(value) => WireValue::String(value),
        serde_json::Value::Array(values) => {
            WireValue::Array(values.into_iter().map(wire_value_from_json).collect())
        }
        serde_json::Value::Object(values) => WireValue::Object(
            values
                .into_iter()
                .map(|(key, value)| (key, wire_value_from_json(value)))
                .collect(),
        ),
    }
}

impl From<&str> for WireValue {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<String> for WireValue {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<i64> for WireValue {
    fn from(value: i64) -> Self {
        Self::Number(value)
    }
}

impl From<bool> for WireValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<Vec<u8>> for WireValue {
    fn from(value: Vec<u8>) -> Self {
        Self::Binary(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IncomingRequestOptions {
    pub channel: Option<MicroservicePattern>,
}

impl IncomingRequestOptions {
    pub fn channel(channel: impl Into<MicroservicePattern>) -> Self {
        Self {
            channel: Some(channel.into()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomingRequestDeserializer;

impl IncomingRequestDeserializer {
    pub fn deserialize_value(
        &self,
        value: WireValue,
        options: Option<&IncomingRequestOptions>,
    ) -> ReadPacket<WireValue, WireValue> {
        if self.is_external_value(&value) {
            self.map_to_schema(value, options)
        } else {
            wire_value_to_read_packet(value)
        }
    }

    pub fn deserialize(
        &self,
        value: ReadPacket<WireValue, WireValue>,
        options: Option<&IncomingRequestOptions>,
    ) -> ReadPacket<WireValue, WireValue> {
        if self.is_external(&value) {
            self.map_to_schema(value.data, options)
        } else if matches!(value.pattern, WireValue::Undefined)
            && (value.data.has_key("pattern") || value.data.has_key("data"))
        {
            wire_value_to_read_packet(value.data)
        } else {
            value
        }
    }

    pub fn is_external(&self, value: &ReadPacket<WireValue, WireValue>) -> bool {
        self.is_external_value(&value.data)
    }

    pub fn is_external_value(&self, value: &WireValue) -> bool {
        if value.is_js_falsy() {
            return true;
        }
        !(value.has_key("pattern") || value.has_key("data"))
    }

    pub fn map_to_schema(
        &self,
        value: WireValue,
        options: Option<&IncomingRequestOptions>,
    ) -> ReadPacket<WireValue, WireValue> {
        match options.and_then(|options| options.channel.as_ref()) {
            Some(channel) => ReadPacket::new(WireValue::String(channel.as_route_key()), value),
            None => ReadPacket::new(WireValue::Undefined, WireValue::Undefined),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomingResponseDeserializer;

impl IncomingResponseDeserializer {
    pub fn deserialize_value(&self, value: WireValue) -> WritePacket<WireValue, WireValue> {
        if self.is_external_value(&value) {
            self.map_value_to_schema(value)
        } else {
            wire_value_to_write_packet(value)
        }
    }

    pub fn deserialize(
        &self,
        value: WritePacket<WireValue, WireValue>,
    ) -> WritePacket<WireValue, WireValue> {
        if self.is_external(&value) {
            self.map_to_schema(value)
        } else {
            value
        }
    }

    pub fn is_external(&self, value: &WritePacket<WireValue, WireValue>) -> bool {
        if value.err.is_some() || value.is_disposed {
            return false;
        }
        let Some(response) = &value.response else {
            return true;
        };
        if matches!(response, WireValue::Undefined) {
            return true;
        }
        if value.err.is_none()
            && value.id.is_none()
            && !value.is_disposed
            && value
                .response
                .as_ref()
                .is_some_and(|response| response.has_key("id"))
        {
            return true;
        }
        false
    }

    pub fn is_external_value(&self, value: &WireValue) -> bool {
        if value.is_js_falsy() {
            return true;
        }
        !(value.has_key("err") || value.has_key("response") || value.has_key("isDisposed"))
    }

    pub fn map_to_schema(
        &self,
        value: WritePacket<WireValue, WireValue>,
    ) -> WritePacket<WireValue, WireValue> {
        let id = value
            .response
            .as_ref()
            .and_then(|response| response.get("id"))
            .and_then(|id| match id {
                WireValue::String(id) => Some(PacketId::new(id.clone())),
                WireValue::Number(id) => Some(PacketId::new(id.to_string())),
                _ => None,
            });

        WritePacket {
            err: None,
            response: Some(value.response.unwrap_or(WireValue::Undefined)),
            is_disposed: true,
            status: None,
            id,
        }
    }

    pub fn map_value_to_schema(&self, value: WireValue) -> WritePacket<WireValue, WireValue> {
        let id = value.get("id").and_then(packet_id_from_wire_value);

        WritePacket {
            err: None,
            response: Some(value),
            is_disposed: true,
            status: None,
            id,
        }
    }
}

pub fn packet_id_from_wire_value(value: &WireValue) -> Option<PacketId> {
    match value {
        WireValue::String(id) => Some(PacketId::new(id.clone())),
        WireValue::Number(id) => Some(PacketId::new(id.to_string())),
        WireValue::Float(id) => Some(PacketId::new(id.clone())),
        _ => None,
    }
}

fn wire_value_to_read_packet(value: WireValue) -> ReadPacket<WireValue, WireValue> {
    let pattern = value
        .get("pattern")
        .cloned()
        .unwrap_or(WireValue::Undefined);
    let data = value.get("data").cloned().unwrap_or(WireValue::Undefined);
    let id = value.get("id").and_then(packet_id_from_wire_value);
    let mut packet = ReadPacket::new(pattern, data);
    packet.id = id;
    packet
}

fn wire_value_to_write_packet(value: WireValue) -> WritePacket<WireValue, WireValue> {
    let err = value.get("err").cloned();
    let response = value.get("response").cloned();
    let is_disposed = matches!(value.get("isDisposed"), Some(WireValue::Bool(true)));
    let id = value.get("id").and_then(packet_id_from_wire_value);

    WritePacket {
        err,
        response,
        is_disposed,
        status: None,
        id,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::microservices::patterns::MicroservicePattern;

    #[test]
    fn identity_serializer_and_deserializer_return_values_unchanged() {
        assert_eq!(IdentitySerializer.serialize("data", None), "data");
        assert_eq!(IdentityDeserializer.deserialize(42, None), 42);
    }

    #[test]
    fn jsonish_serializer_builds_stable_placeholder_wire_shape() {
        let packet = ReadPacket::new(MicroservicePattern::from("sum"), "1,2".to_owned())
            .with_id("request-1");

        assert_eq!(
            JsonishSerializer.serialize(packet, None),
            "{\"pattern\":\"sum\",\"data\":\"1,2\",\"id\":\"request-1\"}"
        );
    }

    #[test]
    fn serializer_record_builder_captures_name_options_and_instance() {
        let record = SerializerRecord::builder(JsonishSerializer)
            .name("jsonish")
            .option("content-type", "application/json")
            .build();

        assert_eq!(record.name, "jsonish");
        assert_eq!(
            record.options.get("content-type"),
            Some(&"application/json".to_owned())
        );
        assert_eq!(
            record.serializer.serialize(
                ReadPacket::new(MicroservicePattern::from("sum"), "1,2".to_owned()),
                Some(&record.options),
            ),
            "{\"pattern\":\"sum\",\"data\":\"1,2\",\"id\":null}"
        );
    }

    #[test]
    fn deserializer_record_builder_captures_name_options_and_instance() {
        let record = DeserializerRecord::builder(IdentityDeserializer)
            .name("identity")
            .option("mode", "passthrough")
            .build();

        assert_eq!(record.name, "identity");
        assert_eq!(record.options.get("mode"), Some(&"passthrough".to_owned()));
        assert_eq!(
            record
                .deserializer
                .deserialize("payload".to_owned(), Some(&record.options)),
            "payload".to_owned()
        );
    }

    #[test]
    fn incoming_request_deserializer_returns_internal_packets_unchanged() {
        let deserializer = IncomingRequestDeserializer;
        let packet = ReadPacket::new(
            WireValue::from("pattern"),
            WireValue::object([
                ("pattern", WireValue::from("pattern")),
                ("data", WireValue::Array(vec![])),
            ]),
        )
        .with_id("1");

        assert_eq!(deserializer.deserialize(packet.clone(), None), packet);
    }

    #[test]
    fn incoming_request_deserializer_maps_raw_internal_values_to_packet_fields() {
        let deserializer = IncomingRequestDeserializer;
        let raw = WireValue::object([
            ("id", WireValue::from("1")),
            ("pattern", WireValue::from("pattern")),
            ("data", WireValue::Array(vec![])),
        ]);

        assert_eq!(
            deserializer.deserialize_value(raw, None),
            ReadPacket::new(WireValue::from("pattern"), WireValue::Array(vec![])).with_id("1")
        );
    }

    #[test]
    fn incoming_request_deserializer_maps_external_values_with_channel() {
        let deserializer = IncomingRequestDeserializer;
        let external = WireValue::object([(
            "array",
            WireValue::Array(vec![
                WireValue::from(1),
                WireValue::from(2),
                WireValue::from(3),
            ]),
        )]);
        let packet = ReadPacket::new(WireValue::Undefined, external.clone());

        assert_eq!(
            deserializer.deserialize(packet, Some(&IncomingRequestOptions::channel("test"))),
            ReadPacket::new(WireValue::from("test"), external)
        );
    }

    #[test]
    fn incoming_request_deserializer_maps_external_values_without_options_to_undefined_schema() {
        let deserializer = IncomingRequestDeserializer;
        let packet = ReadPacket::new(
            WireValue::Undefined,
            WireValue::object(Vec::<(&str, WireValue)>::new()),
        );

        assert_eq!(
            deserializer.deserialize(packet, None),
            ReadPacket::new(WireValue::Undefined, WireValue::Undefined)
        );
    }

    #[test]
    fn incoming_response_deserializer_returns_internal_response_and_error_packets_unchanged() {
        let deserializer = IncomingResponseDeserializer;
        let response = WritePacket::<_, WireValue>::response(WireValue::object(Vec::<(
            &str,
            WireValue,
        )>::new()))
        .with_id("1");
        let err =
            WritePacket::<WireValue, _>::error(WireValue::object(Vec::<(&str, WireValue)>::new()))
                .with_id("1");

        assert_eq!(deserializer.deserialize(response.clone()), response);
        assert_eq!(deserializer.deserialize(err.clone()), err);
    }

    #[test]
    fn incoming_response_deserializer_maps_raw_internal_values_to_packet_fields() {
        let deserializer = IncomingResponseDeserializer;
        let response = WireValue::object([
            ("id", WireValue::from("1")),
            (
                "response",
                WireValue::object(Vec::<(&str, WireValue)>::new()),
            ),
        ]);
        let err = WireValue::object([
            ("id", WireValue::from("2")),
            ("err", WireValue::object(Vec::<(&str, WireValue)>::new())),
        ]);

        assert_eq!(
            deserializer.deserialize_value(response),
            WritePacket::<WireValue, WireValue>::response(WireValue::object(Vec::<(
                &str,
                WireValue,
            )>::new()))
            .with_id("1")
        );
        assert_eq!(
            deserializer.deserialize_value(err),
            WritePacket::<WireValue, WireValue>::error(WireValue::object(
                Vec::<(&str, WireValue,)>::new()
            ))
            .with_id("2")
        );
    }

    #[test]
    fn incoming_response_deserializer_maps_external_values_to_disposed_response() {
        let deserializer = IncomingResponseDeserializer;
        let external = WireValue::object([
            ("id", WireValue::from("1")),
            (
                "array",
                WireValue::Array(vec![
                    WireValue::from(1),
                    WireValue::from(2),
                    WireValue::from(3),
                ]),
            ),
        ]);
        let packet = WritePacket {
            err: None,
            response: Some(external.clone()),
            is_disposed: false,
            status: None,
            id: None,
        };

        assert_eq!(
            deserializer.deserialize(packet),
            WritePacket {
                err: None,
                response: Some(external),
                is_disposed: true,
                status: None,
                id: Some(PacketId::new("1")),
            }
        );
    }

    #[test]
    fn incoming_response_deserializer_maps_raw_external_values_to_disposed_response() {
        let deserializer = IncomingResponseDeserializer;
        let external = WireValue::object([
            ("id", WireValue::from("1")),
            (
                "array",
                WireValue::Array(vec![
                    WireValue::from(1),
                    WireValue::from(2),
                    WireValue::from(3),
                ]),
            ),
        ]);

        assert_eq!(
            deserializer.deserialize_value(external.clone()),
            WritePacket {
                err: None,
                response: Some(external),
                is_disposed: true,
                status: None,
                id: Some(PacketId::new("1")),
            }
        );
    }

    #[test]
    fn wire_value_from_json_preserves_non_integer_json_numbers_as_number_literals() {
        assert_eq!(
            wire_value_from_json(serde_json::json!(12.34)),
            WireValue::Float("12.34".to_owned())
        );
    }
}
