//! RMQ option records from upstream `external/rmq-url.interface.ts`.

use std::collections::BTreeMap;

use crate::microservices::serialization::WireValue;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RmqUrl {
    pub protocol: Option<String>,
    pub hostname: Option<String>,
    pub port: Option<u16>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub locale: Option<String>,
    pub frame_max: Option<u32>,
    pub heartbeat: Option<u32>,
    pub vhost: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AmqpConnectionManagerSocketOptions {
    pub reconnect_time_in_seconds: Option<u64>,
    pub heartbeat_interval_in_seconds: Option<u64>,
    pub client_properties: BTreeMap<String, WireValue>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AmqplibQueueOptions {
    pub durable: Option<bool>,
    pub auto_delete: Option<bool>,
    pub arguments: BTreeMap<String, WireValue>,
    pub message_ttl: Option<u64>,
    pub expires: Option<u64>,
    pub dead_letter_exchange: Option<String>,
    pub dead_letter_routing_key: Option<String>,
    pub max_length: Option<u64>,
    pub max_priority: Option<u8>,
}
