//! Rust scaffold for upstream `packages/microservices`.
//!
//! The module keeps transport/client/server contracts dependency-free for now;
//! concrete network clients can plug into these traits once runtime deps land.

pub mod client;
pub mod constants;
pub mod container;
pub mod context;
pub mod ctx_host;
pub mod decorators;
pub mod deserializers;
pub mod enums;
pub mod errors;
pub mod events;
pub mod exceptions;
pub mod external;
pub mod grpc;
pub mod helpers;
pub mod interfaces;
pub mod kafka;
pub mod listener_metadata_explorer;
pub mod listeners_controller;
pub mod microservices_module;
pub mod module;
pub mod mqtt;
pub mod nats;
pub mod nest_microservice;
pub mod options;
pub mod packets;
pub mod patterns;
pub mod record_builders;
pub mod redis;
pub mod rmq;
pub mod rpc;
pub mod serialization;
pub mod serializers;
pub mod server;
pub mod tcp;
pub mod tokens;
mod transport_skeleton;
pub mod utils;

pub use client::{
    ClientObserverSignal, ClientProxy, ClientProxyFactory, ClientProxyInstance, ClientResult,
    ClientsContainer, ClientsModule, CustomClientProxy, DistinctStatusReplay, InMemoryClientProxy,
    assign_packet_id, create_observer_events, read_packet_from_parts,
};
pub use context::{
    DEFAULT_CALLBACK_METADATA_KEY, DEFAULT_GRPC_CALL_METADATA_KEY,
    DEFAULT_GRPC_CONTEXT_METADATA_KEY,
};
pub use enums::{PatternHandler, RpcParamtype, Transport};
pub use grpc::{
    GrpcClientProxy, GrpcError, GrpcPackageDefinition, GrpcPackageDefinitionOptions, GrpcServer,
    InvalidGrpcDecoratorException, InvalidGrpcPackageDefinitionMissingPackageDefinitionException,
    InvalidGrpcPackageDefinitionMutexException, InvalidGrpcPackageException,
    InvalidGrpcServiceException, RpcDecoratorMetadata, get_grpc_package_definition,
};
pub use kafka::{
    InvalidKafkaClientTopicException, KafkaAssignment, KafkaClientProxy, KafkaGroup,
    KafkaGroupMember, KafkaGroupMemberAssignment, KafkaGroupState, KafkaLogCall, KafkaLogLevel,
    KafkaLogger, KafkaLoggerEntry, KafkaMemberAssignment, KafkaMemberMetadata, KafkaParser,
    KafkaParserConfig, KafkaPreviousAssignment, KafkaReplyPartitionAssigner, KafkaRequest,
    KafkaRequestDeserializer, KafkaRequestInput, KafkaRequestSerializer, KafkaResponseDeserializer,
    KafkaRetriableException, KafkaServer, KafkaStatus, KafkaTopicPartition,
};
pub use mqtt::{
    MqttClientProxy, MqttContext, MqttEventsMap, MqttPacket, MqttPacketData, MqttRecord,
    MqttRecordBuilder, MqttRecordOptions, MqttRecordSerializer, MqttServer, MqttStatus,
};
pub use nats::{
    NatsClientProxy, NatsContext, NatsEventsMap, NatsPacket, NatsPacketData, NatsRecord,
    NatsRecordBuilder, NatsRecordSerializer, NatsRequestJsonDeserializer,
    NatsResponseJsonDeserializer, NatsServer, NatsStatus, SerializedNatsRecord,
    ServersChangedEvent,
};
pub use options::{
    CONTEXT_TOKEN, ClientOptions, ClientProviderOptions, ClientsAsyncProviderKind,
    ClientsDynamicModule, ClientsModuleAsyncOptions, ClientsModuleAsyncOptionsConfig,
    ClientsModuleOptions, ClientsModuleOptionsConfig, ClientsProviderAsyncOptions,
    ClientsProviderMetadata, CustomClientOptions, GrpcOptions, KafkaOptions, MicroserviceOptions,
    MqttOptions, NatsOptions, REQUEST_TOKEN, RedisOptions, RmqOptions, context_token,
};
pub use packets::{InvalidMessageException, PacketId, ReadPacket, WritePacket};
pub use patterns::{
    ClientProperties, EventOrMessageListenerDefinition, ListenerControllerMetadata,
    ListenerMetadataExplorer, ListenerMethodMetadata, MessageRequestProperties,
    MicroservicePattern, PatternMetadata, transform_pattern_to_route,
    transform_pattern_to_route_with_limits,
};
pub use redis::{RedisClientProxy, RedisServer};
pub use rmq::{
    RmqBlockedEvent, RmqClientProxy, RmqContext, RmqEventsMap, RmqPacket, RmqPacketData, RmqRecord,
    RmqRecordBuilder, RmqRecordOptions, RmqRecordSerializer, RmqServer, RmqStatus,
    SerializedRmqPacket,
};
pub use rpc::{
    BaseRpcExceptionFilter, EmptyResponseException, RequestContextHost, RpcContext, RpcError,
    RpcException, RpcExceptionFilterMetadata, RpcExceptionPayload, RpcExceptionResponse,
    RpcExceptionsHandler, RpcParamValue, RpcParamsFactory, RpcProxy, RpcProxyResult,
};
pub use serialization::{
    Deserializer, DeserializerRecord, DeserializerRecordBuilder, IdentityDeserializer,
    IdentitySerializer, IncomingRequestDeserializer, IncomingRequestOptions,
    IncomingResponseDeserializer, JsonishDeserializer, JsonishSerializer, Serializer,
    SerializerRecord, SerializerRecordBuilder, WireValue,
};
pub use server::{
    BoxedMessageHandler, MessageHandler, MessageHandlerMetadata, Server, ServerFactory,
    ServerInstance, ServerState, collect_stream_response_packets,
};
pub use tcp::{TcpClientProxy, TcpOptions, TcpServer};
pub use utils::{
    RpcParamArgsMetadata, RpcParamDecoratorInput, RpcParamMetadata, assign_rpc_param_metadata,
    create_pipes_rpc_param_decorator_metadata, create_rpc_param_decorator_metadata,
    default_callback_metadata, default_grpc_callback_metadata, rpc_param_metadata_key,
};
