//! Port paths for upstream `packages/microservices/decorators`.

pub mod client_decorator;
pub mod ctx_decorator;
pub mod event_pattern_decorator;
pub mod grpc_service_decorator;
pub mod message_pattern_decorator;
pub mod payload_decorator;

pub use client_decorator::ClientProperties;
pub use ctx_decorator::create_rpc_param_decorator_metadata;
pub use event_pattern_decorator::event_pattern_metadata;
pub use grpc_service_decorator::RpcDecoratorMetadata;
pub use message_pattern_decorator::message_pattern_metadata;
pub use payload_decorator::create_pipes_rpc_param_decorator_metadata;
