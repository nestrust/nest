//! MQTT option records from upstream `external/mqtt-options.interface.ts`.

use std::collections::BTreeMap;

use crate::microservices::serialization::WireValue;

pub type QoS = u8;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MqttClientOptions {
    pub port: Option<u16>,
    pub host: Option<String>,
    pub hostname: Option<String>,
    pub path: Option<String>,
    pub protocol: Option<String>,
    pub keepalive: Option<u64>,
    pub client_id: Option<String>,
    pub clean: Option<bool>,
    pub reconnect_period: Option<u64>,
    pub connect_timeout: Option<u64>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub properties: BTreeMap<String, WireValue>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IClientPublishOptions {
    pub qos: QoS,
    pub retain: Option<bool>,
    pub dup: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IClientSubscribeOptions {
    pub qos: QoS,
}
