use std::path::Path;

use crate::factories::{ResourceOptions, ResourceTransport, transform_resource};
use crate::{GeneratedFile, Result, generate};

pub fn generate_resource(
    options: ResourceOptions,
    output_root: &Path,
) -> Result<Vec<GeneratedFile>> {
    let resource_type = options.resource_type.unwrap_or(ResourceTransport::Rest);
    let crud = options.crud.unwrap_or(true);
    let generated = generate(transform_resource(options)?, output_root)?;

    Ok(generated
        .into_iter()
        .filter(|file| includes_resource_file(file, resource_type, crud))
        .collect())
}

fn includes_resource_file(
    file: &GeneratedFile,
    resource_type: ResourceTransport,
    crud: bool,
) -> bool {
    let path = file.path.to_string_lossy().replace('\\', "/");
    let filename = file
        .path
        .file_name()
        .map(|value| value.to_string_lossy())
        .unwrap_or_default();

    if filename.ends_with("_dto.rs") {
        return !is_graphql(resource_type) && crud;
    }
    if filename.ends_with("_input.rs") {
        return is_graphql(resource_type) && crud;
    }
    if filename.ends_with("_resolver.rs") || filename.contains("_resolver.") {
        return is_graphql(resource_type);
    }
    if filename.ends_with(".graphql") {
        return resource_type == ResourceTransport::GraphqlSchemaFirst && crud;
    }
    if filename.ends_with("_controller.rs") || filename.contains("_controller.") {
        return matches!(
            resource_type,
            ResourceTransport::Rest | ResourceTransport::Microservice
        );
    }
    if filename.ends_with("_gateway.rs") || filename.contains("_gateway.") {
        return resource_type == ResourceTransport::Ws;
    }
    if path.contains("/entities/") {
        return crud;
    }

    true
}

fn is_graphql(resource_type: ResourceTransport) -> bool {
    matches!(
        resource_type,
        ResourceTransport::GraphqlCodeFirst | ResourceTransport::GraphqlSchemaFirst
    )
}
