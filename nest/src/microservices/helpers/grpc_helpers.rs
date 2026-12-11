//! Source: nestjs-upstream/packages/microservices/helpers/grpc-helpers.ts.

pub type GrpcError = crate::microservices::grpc::GrpcError;
pub type GrpcPackageDefinition = crate::microservices::grpc::GrpcPackageDefinition;
pub type GrpcPackageDefinitionOptions = crate::microservices::grpc::GrpcPackageDefinitionOptions;

pub fn get_grpc_package_definition(
    options: &GrpcPackageDefinitionOptions,
) -> Result<GrpcPackageDefinition, GrpcError> {
    crate::microservices::grpc::get_grpc_package_definition(options)
}
