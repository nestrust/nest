//! Source: nestjs-upstream/packages/microservices/errors/invalid-grpc-service.exception.ts.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidGrpcServiceException {
    pub name: String,
    pub message: String,
}

impl InvalidGrpcServiceException {
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        Self {
            message: format!("The invalid gRPC service (service \"{name}\" not found)"),
            name,
        }
    }
}

impl fmt::Display for InvalidGrpcServiceException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for InvalidGrpcServiceException {}
