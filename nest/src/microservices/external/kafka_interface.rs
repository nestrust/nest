//! Lightweight KafkaJS type mirrors from upstream `external/kafka.interface.ts`.

pub type Assignment = crate::microservices::kafka::KafkaAssignment;
pub type GroupMember = crate::microservices::kafka::KafkaGroupMember;
pub type GroupMemberAssignment = crate::microservices::kafka::KafkaGroupMemberAssignment;
pub type GroupState = crate::microservices::kafka::KafkaGroupState;
#[allow(non_camel_case_types)]
pub type logLevel = crate::microservices::kafka::KafkaLogLevel;
pub type LogEntry = crate::microservices::kafka::KafkaLoggerEntry;
pub type KafkaMemberAssignment = crate::microservices::kafka::KafkaMemberAssignment;
pub type KafkaMemberMetadata = crate::microservices::kafka::KafkaMemberMetadata;
pub type TopicPartition = crate::microservices::kafka::KafkaTopicPartition;
pub type WireValue = crate::microservices::serialization::WireValue;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KafkaConfig {
    pub brokers: Vec<String>,
    pub client_id: Option<String>,
    pub group_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RetryOptions {
    pub retries: Option<u32>,
    pub initial_retry_time: Option<u64>,
    pub max_retry_time: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub key: Option<WireValue>,
    pub value: Option<WireValue>,
    pub partition: Option<i32>,
    pub headers: Option<crate::microservices::kafka::KafkaHeadersMap>,
    pub timestamp: Option<String>,
}
