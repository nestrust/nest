//! Source: nestjs-upstream/packages/microservices/errors/invalid-grpc-package-definition-missing-package-definition.exception.ts.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidGrpcPackageDefinitionMissingPackageDefinitionException;

impl fmt::Display for InvalidGrpcPackageDefinitionMissingPackageDefinitionException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(
            "Invalid gRPC configuration. protoPath or packageDefinition must be defined.",
        )
    }
}

impl std::error::Error for InvalidGrpcPackageDefinitionMissingPackageDefinitionException {}
