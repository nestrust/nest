//! Constants from upstream `packages/microservices/constants.ts`.

pub const TCP_DEFAULT_PORT: u16 = 3000;
pub const TCP_DEFAULT_HOST: &str = "localhost";
pub const REDIS_DEFAULT_PORT: u16 = 6379;
pub const REDIS_DEFAULT_HOST: &str = "localhost";
pub const NATS_DEFAULT_URL: &str = "nats://localhost:4222";
pub const MQTT_DEFAULT_URL: &str = "mqtt://localhost:1883";
pub const GRPC_DEFAULT_URL: &str = "localhost:5000";
pub const RQM_DEFAULT_URL: &str = "amqp://localhost";
pub const KAFKA_DEFAULT_BROKER: &str = "localhost:9092";
pub const KAFKA_DEFAULT_CLIENT: &str = "nestjs-consumer";
pub const KAFKA_DEFAULT_GROUP: &str = "nestjs-group";
pub const MQTT_SEPARATOR: &str = "/";
pub const MQTT_WILDCARD_SINGLE: &str = "+";
pub const MQTT_WILDCARD_ALL: &str = "#";
pub const RQM_DEFAULT_QUEUE: &str = "";
pub const RQM_DEFAULT_PREFETCH_COUNT: u16 = 0;
pub const RQM_DEFAULT_IS_GLOBAL_PREFETCH_COUNT: bool = false;
pub const RQM_DEFAULT_NOACK: bool = true;
pub const RQM_DEFAULT_PERSISTENT: bool = false;
pub const RQM_DEFAULT_NO_ASSERT: bool = false;
pub const RMQ_SEPARATOR: &str = ".";
pub const RMQ_WILDCARD_SINGLE: &str = "*";
pub const RMQ_WILDCARD_ALL: &str = "#";

pub const ECONNREFUSED: &str = "ECONNREFUSED";
pub const CONN_ERR: &str = "CONN_ERR";
pub const EADDRINUSE: &str = "EADDRINUSE";
pub const ENOTFOUND: &str = "ENOTFOUND";

pub const PATTERN_METADATA: &str = "microservices:pattern";
pub const PATTERN_EXTRAS_METADATA: &str = "microservices:pattern_extras";
pub const TRANSPORT_METADATA: &str = "microservices:transport";
pub const CLIENT_CONFIGURATION_METADATA: &str = "microservices:client";
pub const PATTERN_HANDLER_METADATA: &str = "microservices:handler_type";
pub const CLIENT_METADATA: &str = "microservices:is_client_instance";
pub const PARAM_ARGS_METADATA: &str = "route_args_metadata";
pub const REQUEST_PATTERN_METADATA: &str = "microservices:request_pattern";
pub const REPLY_PATTERN_METADATA: &str = "microservices:reply_pattern";

pub const GRPC_DEFAULT_PROTO_LOADER: &str = "@grpc/proto-loader";
pub const NO_MESSAGE_HANDLER: &str =
    "There is no matching message handler defined in the remote service.";
pub const DISCONNECTED_RMQ_MESSAGE: &str = "Disconnected from RMQ. Trying to reconnect.";
pub const CONNECTION_FAILED_MESSAGE: &str =
    "Connection to transport failed. Trying to reconnect...";
pub const UNBLOCKED_RMQ_MESSAGE: &str = "RMQ broker has unblocked the connection.";
pub const NATS_DEFAULT_GRACE_PERIOD: u64 = 10000;

pub fn rqm_no_event_handler(pattern: impl AsRef<str>) -> String {
    format!(
        "An unsupported event was received. It has been negative acknowledged, so it will not be re-delivered. Pattern: {}",
        pattern.as_ref()
    )
}

pub fn rqm_no_message_handler(pattern: impl AsRef<str>) -> String {
    format!(
        "An unsupported message was received. It has been negative acknowledged, so it will not be re-delivered. Pattern: {}",
        pattern.as_ref()
    )
}

pub fn no_event_handler(pattern: impl AsRef<str>) -> String {
    format!(
        "There is no matching event handler defined in the remote service. Event pattern: {}",
        pattern.as_ref()
    )
}

pub fn blocked_rmq_message(reason: impl AsRef<str>) -> String {
    format!(
        "RMQ broker has blocked the connection (flow control). Reason: {}",
        reason.as_ref()
    )
}
