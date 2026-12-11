//! Enums ported from upstream `packages/microservices/enums`.

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Transport {
    #[default]
    Tcp = 0,
    Redis = 1,
    Nats = 2,
    Mqtt = 3,
    Grpc = 4,
    Rmq = 5,
    Kafka = 6,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PatternHandler {
    Message = 1,
    Event = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RpcParamtype {
    Payload = 3,
    Context = 6,
    GrpcCall = 9,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KafkaHeaders {
    Acknowledgment,
    BatchConvertedHeaders,
    Consumer,
    CorrelationId,
    DeliveryAttempt,
    DltExceptionFqcn,
    DltExceptionMessage,
    DltExceptionStacktrace,
    DltOriginalOffset,
    DltOriginalPartition,
    DltOriginalTimestamp,
    DltOriginalTimestampType,
    DltOriginalTopic,
    GroupId,
    MessageKey,
    NativeHeaders,
    Offset,
    PartitionId,
    Prefix,
    RawData,
    Received,
    ReceivedMessageKey,
    ReceivedPartitionId,
    ReceivedTimestamp,
    ReceivedTopic,
    RecordMetadata,
    ReplyPartition,
    ReplyTopic,
    Timestamp,
    TimestampType,
    Topic,
    NestErr,
    NestIsDisposed,
}

impl KafkaHeaders {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Acknowledgment => "kafka_acknowledgment",
            Self::BatchConvertedHeaders => "kafka_batchConvertedHeaders",
            Self::Consumer => "kafka_consumer",
            Self::CorrelationId => "kafka_correlationId",
            Self::DeliveryAttempt => "kafka_deliveryAttempt",
            Self::DltExceptionFqcn => "kafka_dlt-exception-fqcn",
            Self::DltExceptionMessage => "kafka_dlt-exception-message",
            Self::DltExceptionStacktrace => "kafka_dlt-exception-stacktrace",
            Self::DltOriginalOffset => "kafka_dlt-original-offset",
            Self::DltOriginalPartition => "kafka_dlt-original-partition",
            Self::DltOriginalTimestamp => "kafka_dlt-original-timestamp",
            Self::DltOriginalTimestampType => "kafka_dlt-original-timestamp-type",
            Self::DltOriginalTopic => "kafka_dlt-original-topic",
            Self::GroupId => "kafka_groupId",
            Self::MessageKey => "kafka_messageKey",
            Self::NativeHeaders => "kafka_nativeHeaders",
            Self::Offset => "kafka_offset",
            Self::PartitionId => "kafka_partitionId",
            Self::Prefix => "kafka_",
            Self::RawData => "kafka_data",
            Self::Received => "kafka_received",
            Self::ReceivedMessageKey => "kafka_receivedMessageKey",
            Self::ReceivedPartitionId => "kafka_receivedPartitionId",
            Self::ReceivedTimestamp => "kafka_receivedTimestamp",
            Self::ReceivedTopic => "kafka_receivedTopic",
            Self::RecordMetadata => "kafka_recordMetadata",
            Self::ReplyPartition => "kafka_replyPartition",
            Self::ReplyTopic => "kafka_replyTopic",
            Self::Timestamp => "kafka_timestamp",
            Self::TimestampType => "kafka_timestampType",
            Self::Topic => "kafka_topic",
            Self::NestErr => "kafka_nest-err",
            Self::NestIsDisposed => "kafka_nest-is-disposed",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transport_defaults_to_tcp_like_upstream_factory() {
        assert_eq!(Transport::default(), Transport::Tcp);
        assert_eq!(Transport::Tcp as u8, 0);
        assert_eq!(Transport::Kafka as u8, 6);
    }

    #[test]
    fn pattern_handler_values_match_upstream_enum() {
        assert_eq!(PatternHandler::Message as u8, 1);
        assert_eq!(PatternHandler::Event as u8, 2);
    }

    #[test]
    fn rpc_paramtype_values_match_route_paramtypes() {
        assert_eq!(RpcParamtype::Payload as u8, 3);
        assert_eq!(RpcParamtype::Context as u8, 6);
        assert_eq!(RpcParamtype::GrpcCall as u8, 9);
    }

    #[test]
    fn kafka_header_names_match_upstream_enum() {
        assert_eq!(
            KafkaHeaders::Acknowledgment.as_str(),
            "kafka_acknowledgment"
        );
        assert_eq!(
            KafkaHeaders::BatchConvertedHeaders.as_str(),
            "kafka_batchConvertedHeaders"
        );
        assert_eq!(KafkaHeaders::CorrelationId.as_str(), "kafka_correlationId");
        assert_eq!(
            KafkaHeaders::DltExceptionFqcn.as_str(),
            "kafka_dlt-exception-fqcn"
        );
        assert_eq!(KafkaHeaders::GroupId.as_str(), "kafka_groupId");
        assert_eq!(KafkaHeaders::Prefix.as_str(), "kafka_");
        assert_eq!(KafkaHeaders::RawData.as_str(), "kafka_data");
        assert_eq!(KafkaHeaders::ReplyTopic.as_str(), "kafka_replyTopic");
        assert_eq!(KafkaHeaders::NestErr.as_str(), "kafka_nest-err");
        assert_eq!(
            KafkaHeaders::NestIsDisposed.as_str(),
            "kafka_nest-is-disposed"
        );
    }
}
