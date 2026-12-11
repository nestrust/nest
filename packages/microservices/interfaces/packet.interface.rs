use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub type PacketMetadata = BTreeMap<String, String>;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReadPacket {
    pub pattern: Value,
    #[serde(default)]
    pub data: Value,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub metadata: PacketMetadata,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WritePacket {
    pub id: String,
    #[serde(
        default,
        deserialize_with = "presentValue",
        skip_serializing_if = "Option::is_none"
    )]
    pub err: Option<Value>,
    #[serde(
        default,
        deserialize_with = "presentValue",
        skip_serializing_if = "Option::is_none"
    )]
    pub response: Option<Value>,
    #[serde(default, rename = "isDisposed", skip_serializing_if = "isFalse")]
    pub isDisposed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

fn presentValue<'de, D: Deserializer<'de>>(input: D) -> Result<Option<Value>, D::Error> {
    Value::deserialize(input).map(Some)
}
fn isFalse(value: &bool) -> bool {
    !*value
}
impl WritePacket {
    pub fn next(id: &str, response: Value) -> Self {
        Self {
            id: id.into(),
            err: None,
            response: Some(response),
            isDisposed: false,
            status: None,
        }
    }
    pub fn complete(id: &str) -> Self {
        Self {
            id: id.into(),
            err: None,
            response: None,
            isDisposed: true,
            status: None,
        }
    }
    pub fn error(id: &str, error: Value) -> Self {
        Self {
            id: id.into(),
            err: Some(error),
            response: None,
            isDisposed: true,
            status: Some("error".into()),
        }
    }
}
pub type IncomingRequest = ReadPacket;
pub type OutgoingRequest = ReadPacket;
pub type OutgoingEvent = ReadPacket;
pub type IncomingResponse = WritePacket;
pub type OutgoingResponse = WritePacket;
