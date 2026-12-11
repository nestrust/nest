//! Source: nestjs-upstream/packages/microservices/errors/invalid-grpc-package.exception.ts.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidGrpcPackageException {
    pub name: String,
    pub message: String,
}

impl InvalidGrpcPackageException {
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        Self {
            message: format!("The invalid gRPC package (package \"{name}\" not found)"),
            name,
        }
    }
}

impl fmt::Display for InvalidGrpcPackageException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for InvalidGrpcPackageException {}
