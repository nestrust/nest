use schematics::factories::{
    AngularAppOptions, ApplicationOptions, ConfigurationOptions, LibraryOptions, ResourceOptions,
    ResourceTransport, SubAppOptions,
};
use schematics::generators::{
    generate_angular_app, generate_application, generate_configuration, generate_library,
    generate_sub_app,
};
use schematics::resource::generate_resource;
use schematics::{
    DEFAULT_LANGUAGE, DEFAULT_SPEC_FILE_SUFFIX, GenerateOptions, generate, load_collection,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn map(files: Vec<schematics::GeneratedFile>, root: &Path) -> BTreeMap<String, String> {
    files
        .into_iter()
        .map(|file| {
            (
                file.path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/"),
                file.contents,
            )
        })
        .collect()
}

fn simple_options(schematic: &str, name: &str) -> GenerateOptions {
    GenerateOptions {
        schematic: schematic.to_string(),
        name: name.to_string(),
        path: Some(PathBuf::from("src")),
        language: DEFAULT_LANGUAGE.to_string(),
        spec: false,
        flat: false,
        spec_file_suffix: DEFAULT_SPEC_FILE_SUFFIX.to_string(),
        extra: BTreeMap::new(),
    }
}

#[test]
fn golden_coverage_matches_every_schematic_in_collection() {
    let collection = load_collection().unwrap();
    let actual = collection
        .schematics
        .keys()
        .cloned()
        .collect::<BTreeSet<_>>();
    let expected = [
        "application",
        "angular-app",
        "class",
        "controller",
        "decorator",
        "filter",
        "gateway",
        "guard",
        "interceptor",
        "interface",
        "middleware",
        "module",
        "pipe",
        "provider",
        "service",
        "resolver",
        "configuration",
        "library",
        "sub-app",
        "resource",
    ]
    .into_iter()
    .map(str::to_string)
    .collect();
    assert_eq!(actual, expected);
}

#[test]
fn all_simple_schematics_emit_rs_payloads() {
    let cases = [
        ("class", "AuditLog", "src/audit-log/audit_log.rs"),
        ("controller", "cats", "src/cats/cats_controller.rs"),
        ("decorator", "roles", "src/roles/roles_decorator.rs"),
        (
            "filter",
            "http-exception",
            "src/http-exception/http_exception_filter.rs",
        ),
        ("gateway", "events", "src/events/events_gateway.rs"),
        ("guard", "auth", "src/auth/auth_guard.rs"),
        (
            "interceptor",
            "logging",
            "src/logging/logging_interceptor.rs",
        ),
        (
            "interface",
            "user-profile",
            "src/user-profile/user_profile_interface.rs",
        ),
        ("middleware", "logger", "src/logger/logger_middleware.rs"),
        (
            "module",
            "admin-panel",
            "src/admin-panel/admin_panel_module.rs",
        ),
        ("pipe", "parse-int", "src/parse-int/parse_int_pipe.rs"),
        ("provider", "cache-store", "src/cache-store/cache_store.rs"),
        ("service", "audit-log", "src/audit-log/audit_log_service.rs"),
        ("resolver", "users", "src/users/users_resolver.rs"),
    ];

    for (schematic, name, path) in cases {
        let root = std::env::temp_dir().join(format!("nestrs-factory-{schematic}"));
        let files = map(
            generate(simple_options(schematic, name), &root).unwrap(),
            &root,
        );
        assert!(
            files.contains_key(path),
            "{schematic} should generate {path}"
        );
        assert!(files[path].contains("pub ") || files[path].contains("trait "));
    }
}

#[test]
fn high_level_generators_emit_rust_projects() {
    let root = std::env::temp_dir().join("nestrs-high-level-rs");
    let app = map(
        generate_application(
            ApplicationOptions {
                name: "Cats API".to_string(),
                author: Some("Nest RS".to_string()),
                description: Some("Rust cats".to_string()),
                directory: None,
                strict: Some(true),
                version: Some("1.2.3".to_string()),
                language: None,
                package_manager: None,
                dependencies: None,
                dev_dependencies: None,
                spec: None,
                spec_file_suffix: None,
            },
            &root,
        )
        .unwrap(),
        &root,
    );
    assert!(app.contains_key("cats-api/Cargo.toml"));
    assert!(app.contains_key("cats-api/src/main.rs"));

    let config = map(
        generate_configuration(
            ConfigurationOptions {
                project: Some(PathBuf::from("config")),
                language: None,
                collection: Some("schematics".to_string()),
                source_root: Some("src".to_string()),
            },
            &root,
        )
        .unwrap(),
        &root,
    );
    assert!(config["config/nestrs-cli.json"].contains("\"language\": \"rs\""));

    let angular = map(
        generate_angular_app(
            AngularAppOptions {
                init_app: Some(true),
                name: Some("Web Client".to_string()),
            },
            &root,
        )
        .unwrap(),
        &root,
    );
    assert!(angular.contains_key("angular/angular_module.rs"));

    let library = map(
        generate_library(
            LibraryOptions {
                name: "CatsCore".to_string(),
                prefix: None,
                language: None,
                path: None,
                root_dir: None,
            },
            &root,
        )
        .unwrap(),
        &root,
    );
    assert!(library.contains_key("libs/cats-core/Cargo.toml"));

    let sub_app = map(
        generate_sub_app(SubAppOptions::default(), &root).unwrap(),
        &root,
    );
    assert!(sub_app.contains_key("apps/app/Cargo.toml"));

    let resource = map(
        generate_resource(
            ResourceOptions {
                name: "users".to_string(),
                path: Some(PathBuf::from("src")),
                source_root: None,
                language: None,
                flat: None,
                spec: None,
                spec_file_suffix: None,
                resource_type: Some(ResourceTransport::Ws),
                skip_import: None,
                crud: None,
                is_swagger_installed: None,
            },
            &root,
        )
        .unwrap(),
        &root,
    );
    assert!(resource.contains_key("src/users/users_gateway.rs"));
}
