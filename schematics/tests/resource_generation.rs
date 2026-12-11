use schematics::factories::{ResourceOptions, ResourceTransport};
use schematics::resource::generate_resource;
use std::path::PathBuf;

fn options(resource_type: ResourceTransport) -> ResourceOptions {
    ResourceOptions {
        name: "users".to_string(),
        path: Some(PathBuf::from("src")),
        source_root: None,
        language: None,
        flat: None,
        spec: None,
        spec_file_suffix: None,
        resource_type: Some(resource_type),
        skip_import: None,
        crud: None,
        is_swagger_installed: None,
    }
}

fn paths(resource_type: ResourceTransport) -> Vec<String> {
    let root = std::env::temp_dir().join(format!("nestrs-resource-{}", resource_type.as_str()));
    let mut paths = generate_resource(options(resource_type), &root)
        .unwrap()
        .into_iter()
        .map(|file| {
            file.path
                .strip_prefix(&root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/")
        })
        .collect::<Vec<_>>();
    paths.sort();
    paths
}

#[test]
fn rest_and_microservice_emit_controller_dto_service_module() {
    for transport in [ResourceTransport::Rest, ResourceTransport::Microservice] {
        let paths = paths(transport);
        assert!(paths.contains(&"src/users/users_controller.rs".to_string()));
        assert!(paths.contains(&"src/users/users_service.rs".to_string()));
        assert!(paths.contains(&"src/users/users_module.rs".to_string()));
        assert!(paths.contains(&"src/users/dto/create_user_dto.rs".to_string()));
        assert!(!paths.iter().any(|path| path.ends_with("_resolver.rs")));
        assert!(!paths.iter().any(|path| path.ends_with("_gateway.rs")));
    }
}

#[test]
fn graphql_and_ws_modes_filter_rust_files() {
    let code_first = paths(ResourceTransport::GraphqlCodeFirst);
    assert!(code_first.contains(&"src/users/users_resolver.rs".to_string()));
    assert!(code_first.contains(&"src/users/entities/user_entity.rs".to_string()));
    assert!(
        !code_first
            .iter()
            .any(|path| path.ends_with("_controller.rs"))
    );

    let schema_first = paths(ResourceTransport::GraphqlSchemaFirst);
    assert!(schema_first.contains(&"src/users/users.graphql".to_string()));
    assert!(schema_first.contains(&"src/users/users_resolver.rs".to_string()));

    let ws = paths(ResourceTransport::Ws);
    assert!(ws.contains(&"src/users/users_gateway.rs".to_string()));
    assert!(!ws.iter().any(|path| path.ends_with("_controller.rs")));
    assert!(!ws.iter().any(|path| path.ends_with("_resolver.rs")));
}
