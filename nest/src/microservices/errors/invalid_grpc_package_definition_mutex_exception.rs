//! Source: nestjs-upstream/packages/microservices/errors/invalid-grpc-package-definition-mutex.exception.ts.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidGrpcPackageDefinitionMutexException;

impl fmt::Display for InvalidGrpcPackageDefinitionMutexException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(
            "Invalid gRPC configuration. Both protoPath and packageDefinition cannot be defined at the same time.",
        )
    }
}

impl std::error::Error for InvalidGrpcPackageDefinitionMutexException {}
