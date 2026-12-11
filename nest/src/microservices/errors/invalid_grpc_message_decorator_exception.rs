//! Source: nestjs-upstream/packages/microservices/errors/invalid-grpc-message-decorator.exception.ts.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RpcDecoratorMetadata {
    pub service: String,
    pub rpc: String,
    pub streaming: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidGrpcMessageDecoratorException {
    pub metadata: RpcDecoratorMetadata,
    pub message: String,
}

impl InvalidGrpcMessageDecoratorException {
    pub fn new(metadata: RpcDecoratorMetadata) -> Self {
        let message = format!(
            "The invalid gRPC decorator (method \"{}\" in service \"{}\")",
            metadata.rpc, metadata.service
        );
        Self { metadata, message }
    }
}

impl fmt::Display for InvalidGrpcMessageDecoratorException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for InvalidGrpcMessageDecoratorException {}
