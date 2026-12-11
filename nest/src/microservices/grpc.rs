//! gRPC transport skeleton plus helpers/errors for upstream `client-grpc.ts`,
//! `server-grpc.ts`, `helpers/grpc-helpers.ts`, and gRPC error files.
//!
//! A future networked adapter can map this surface onto `tonic` and `prost`
//! once external dependencies are allowed.

use super::options::GrpcOptions;
use super::transport_skeleton::define_transport_skeleton;
use std::fmt;

define_transport_skeleton!(GrpcOptions, GrpcClientProxy, GrpcServer);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GrpcPackageDefinition {
    Provided(String),
    Loaded {
        proto_path: Vec<String>,
        loader_options: Option<String>,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GrpcPackageDefinitionOptions {
    pub proto_path: Vec<String>,
    pub package_definition: Option<String>,
    pub loader_options: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GrpcError {
    InvalidPackageDefinitionMutex(InvalidGrpcPackageDefinitionMutexException),
    InvalidPackageDefinitionMissing(InvalidGrpcPackageDefinitionMissingPackageDefinitionException),
}

impl fmt::Display for GrpcError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPackageDefinitionMutex(error) => error.fmt(formatter),
            Self::InvalidPackageDefinitionMissing(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for GrpcError {}

pub fn get_grpc_package_definition(
    options: &GrpcPackageDefinitionOptions,
) -> Result<GrpcPackageDefinition, GrpcError> {
    let has_proto_path = !options.proto_path.is_empty();
    let has_package_definition = options.package_definition.is_some();

    if has_proto_path && has_package_definition {
        return Err(GrpcError::InvalidPackageDefinitionMutex(
            InvalidGrpcPackageDefinitionMutexException,
        ));
    }
    if !has_proto_path && !has_package_definition {
        return Err(GrpcError::InvalidPackageDefinitionMissing(
            InvalidGrpcPackageDefinitionMissingPackageDefinitionException,
        ));
    }

    Ok(match &options.package_definition {
        Some(definition) => GrpcPackageDefinition::Provided(definition.clone()),
        None => GrpcPackageDefinition::Loaded {
            proto_path: options.proto_path.clone(),
            loader_options: options.loader_options.clone(),
        },
    })
}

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RpcDecoratorMetadata {
    pub service: String,
    pub rpc: String,
    pub streaming: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidGrpcDecoratorException {
    pub metadata: RpcDecoratorMetadata,
    pub message: String,
}

impl InvalidGrpcDecoratorException {
    pub fn new(metadata: RpcDecoratorMetadata) -> Self {
        let message = format!(
            "The invalid gRPC decorator (method \"{}\" in service \"{}\")",
            metadata.rpc, metadata.service
        );
        Self { metadata, message }
    }
}

impl fmt::Display for InvalidGrpcDecoratorException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for InvalidGrpcDecoratorException {}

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::microservices::{
        ClientProxy, MicroservicePattern, ReadPacket, Server, Transport, WritePacket,
    };

    #[test]
    fn grpc_client_and_server_use_typed_options_and_shared_contracts() {
        let options = GrpcOptions {
            url: Some("http://localhost:50051".to_owned()),
            package: vec!["orders".to_owned()],
            proto_path: vec!["orders.proto".to_owned()],
            ..GrpcOptions::default()
        };
        let mut client = GrpcClientProxy::new(options.clone());
        let mut server = GrpcServer::new(options);

        assert_eq!(GrpcOptions::TRANSPORT, Transport::Grpc);
        client.connect().unwrap();
        assert!(
            client
                .send(ReadPacket::new(
                    MicroservicePattern::from("OrdersService.Find"),
                    "42".to_owned(),
                ))
                .is_ok()
        );

        server.add_handler(
            MicroservicePattern::from("OrdersService.Find"),
            Box::new(|packet: ReadPacket<String>| {
                WritePacket::response(format!("order:{}", packet.data))
            }),
        );

        assert_eq!(
            server
                .handle(ReadPacket::new(
                    MicroservicePattern::from("OrdersService.Find"),
                    "42".to_owned(),
                ))
                .unwrap()
                .response,
            Some("order:42".to_owned())
        );
    }

    #[test]
    fn grpc_package_definition_helper_matches_upstream_validation() {
        assert_eq!(
            get_grpc_package_definition(&GrpcPackageDefinitionOptions::default())
                .unwrap_err()
                .to_string(),
            "Invalid gRPC configuration. protoPath or packageDefinition must be defined."
        );

        assert_eq!(
            get_grpc_package_definition(&GrpcPackageDefinitionOptions {
                proto_path: vec!["service.proto".to_owned()],
                package_definition: Some("definition".to_owned()),
                loader_options: None,
            })
            .unwrap_err()
            .to_string(),
            "Invalid gRPC configuration. Both protoPath and packageDefinition cannot be defined at the same time."
        );

        assert_eq!(
            get_grpc_package_definition(&GrpcPackageDefinitionOptions {
                proto_path: vec!["service.proto".to_owned()],
                package_definition: None,
                loader_options: Some("loader".to_owned()),
            })
            .unwrap(),
            GrpcPackageDefinition::Loaded {
                proto_path: vec!["service.proto".to_owned()],
                loader_options: Some("loader".to_owned()),
            }
        );

        assert_eq!(
            get_grpc_package_definition(&GrpcPackageDefinitionOptions {
                proto_path: Vec::new(),
                package_definition: Some("definition".to_owned()),
                loader_options: None,
            })
            .unwrap(),
            GrpcPackageDefinition::Provided("definition".to_owned())
        );
    }

    #[test]
    fn grpc_error_messages_match_upstream() {
        assert_eq!(
            InvalidGrpcDecoratorException::new(RpcDecoratorMetadata {
                service: "HeroService".to_owned(),
                rpc: "FindOne".to_owned(),
                streaming: "no_stream".to_owned(),
            })
            .to_string(),
            "The invalid gRPC decorator (method \"FindOne\" in service \"HeroService\")"
        );
        assert_eq!(
            InvalidGrpcServiceException::new("HeroService").to_string(),
            "The invalid gRPC service (service \"HeroService\" not found)"
        );
        assert_eq!(
            InvalidGrpcPackageException::new("hero").to_string(),
            "The invalid gRPC package (package \"hero\" not found)"
        );
    }
}
