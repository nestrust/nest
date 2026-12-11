use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use cli::add_action::{
    AddActionRequest, AddExecutionPlan, SCHEMATICS_CLI_RELATIVE_PATH, create_add_action_plan,
    create_add_execution_plan, create_add_schematic_execution_plan, find_closest_schematics_binary,
    get_collection_name, get_package_name, get_tag_name,
};
use cli::configuration::{Configuration, ProjectConfiguration};
use cli::info_action::{
    NestDependency, PackageJsonDependency, PackageManagerInformation, SystemInformation,
    build_nest_versions_warning_message, create_info_action_plan,
};
use cli::package_managers::PackageManager;

#[test]
fn add_action_splits_library_package_collection_and_tag_like_upstream() {
    assert_eq!(
        get_package_name("@nestrs/swagger@latest"),
        "@nestrs/swagger"
    );
    assert_eq!(
        get_tag_name("@nestrs/swagger@latest"),
        Some("latest".to_string())
    );
    assert_eq!(
        get_collection_name("@nestrs/swagger/plugin", "@nestrs/swagger"),
        "@nestrs/swagger/plugin"
    );
    assert_eq!(get_package_name("foo/bar@next"), "foo");
    assert_eq!(get_tag_name("foo@next"), Some("next".to_string()));
}

#[test]
fn add_action_plan_models_install_and_schematic_execution() {
    let mut configuration = Configuration::default();
    configuration.projects = BTreeMap::from([(
        "api".to_string(),
        ProjectConfiguration {
            source_root: Some("apps/api/src".to_string()),
            ..ProjectConfiguration::default()
        },
    )]);

    let plan = create_add_action_plan(AddActionRequest {
        library: "@nestrs/swagger@next".to_string(),
        skip_install: false,
        dry_run: false,
        project: Some("api".to_string()),
        source_root: None,
        extra_flags: vec!["--debug=true".to_string()],
        package_manager: PackageManager::Npm,
        configuration,
    });

    assert_eq!(plan.package_name, "@nestrs/swagger");
    assert_eq!(plan.collection_name, "@nestrs/swagger");
    assert_eq!(plan.tag_name, "next");
    assert_eq!(plan.source_root, "apps/api/src");
    assert_eq!(
        plan.install_command
            .as_ref()
            .map(|command| command.raw_full_command()),
        None
    );
    assert_eq!(
        plan.schematic_command,
        "@nestrs/swagger:nest-add --source-root=\"apps/api/src\" --debug=true"
    );
}

#[test]
fn add_action_plan_skips_install_for_dry_run_or_skip_install() {
    let plan = create_add_action_plan(AddActionRequest {
        library: "library".to_string(),
        skip_install: true,
        dry_run: true,
        project: None,
        source_root: Some("src".to_string()),
        extra_flags: Vec::new(),
        package_manager: PackageManager::Yarn,
        configuration: Configuration::default(),
    });

    assert_eq!(plan.install_command, None);
    assert_eq!(
        plan.schematic_command,
        "library:nest-add --source-root=\"src\" --dry-run"
    );
}

#[test]
fn add_schematic_execution_plan_runs_closest_angular_schematics_binary() {
    let root = temp_dir("add-schematic-runner");
    let app = root.join("apps/api");
    let binary = root.join(SCHEMATICS_CLI_RELATIVE_PATH);
    fs::create_dir_all(binary.parent().unwrap()).unwrap();
    fs::create_dir_all(&app).unwrap();
    fs::write(&binary, "console.log('schematics')").unwrap();

    let plan = create_add_action_plan(AddActionRequest {
        library: "@nestrs/swagger".to_string(),
        skip_install: true,
        dry_run: false,
        project: None,
        source_root: Some("apps/api/src".to_string()),
        extra_flags: vec!["--document-builder=true".to_string()],
        package_manager: PackageManager::Npm,
        configuration: Configuration::default(),
    });

    let execution = create_add_schematic_execution_plan(&plan, &app).unwrap();

    assert_eq!(execution.schematics_binary, binary);
    assert_eq!(execution.command.binary, "node");
    assert_eq!(execution.command.cwd, Some(app));
    assert_eq!(
        execution.command.raw_full_command(),
        format!(
            "node \"{}\" @nestrs/swagger:nest-add --source-root=\"apps/api/src\" --document-builder=true",
            execution.schematics_binary.display()
        )
    );

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn add_execution_plan_prefers_native_handler_for_ported_collection() {
    let root = temp_dir("native-add-plan");
    fs::create_dir_all(&root).unwrap();
    let plan = create_add_action_plan(AddActionRequest {
        library: "@nestrs/config".to_string(),
        skip_install: true,
        dry_run: false,
        project: None,
        source_root: Some("src".to_string()),
        extra_flags: vec!["--future=true".to_string()],
        package_manager: PackageManager::Npm,
        configuration: Configuration::default(),
    });

    let execution = create_add_execution_plan(&plan, &["--future=true".to_string()], &root)
        .expect("native plan should not need node_modules schematics");

    assert_eq!(
        execution,
        AddExecutionPlan::Native(cli::add_action::AddNativeExecutionPlan {
            collection_name: "@nestrs/config".to_string(),
            source_root: "src".to_string(),
            extra_flags: vec!["--future=true".to_string()],
            dry_run: false,
        })
    );

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn add_execution_plan_prefers_native_handler_for_microservices() {
    let root = temp_dir("native-microservices-add-plan");
    fs::create_dir_all(&root).unwrap();
    let plan = create_add_action_plan(AddActionRequest {
        library: "@nestrs/microservices".to_string(),
        skip_install: true,
        dry_run: false,
        project: None,
        source_root: Some("src".to_string()),
        extra_flags: Vec::new(),
        package_manager: PackageManager::Npm,
        configuration: Configuration::default(),
    });

    let execution = create_add_execution_plan(&plan, &[], &root)
        .expect("microservices native plan should not need node_modules schematics");

    assert_eq!(
        execution,
        AddExecutionPlan::Native(cli::add_action::AddNativeExecutionPlan {
            collection_name: "@nestrs/microservices".to_string(),
            source_root: "src".to_string(),
            extra_flags: Vec::new(),
            dry_run: false,
        })
    );

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn add_execution_plan_falls_back_to_node_schematics_for_custom_collection() {
    let root = temp_dir("fallback-add-plan");
    let binary = root.join(SCHEMATICS_CLI_RELATIVE_PATH);
    fs::create_dir_all(binary.parent().unwrap()).unwrap();
    fs::write(&binary, "console.log('schematics')").unwrap();
    let plan = create_add_action_plan(AddActionRequest {
        library: "custom-library".to_string(),
        skip_install: true,
        dry_run: false,
        project: None,
        source_root: Some("src".to_string()),
        extra_flags: Vec::new(),
        package_manager: PackageManager::Npm,
        configuration: Configuration::default(),
    });

    let execution = create_add_execution_plan(&plan, &[], &root).unwrap();

    match execution {
        AddExecutionPlan::Node(node) => {
            assert_eq!(node.schematics_binary, binary);
            assert_eq!(node.command.binary, "node");
        }
        AddExecutionPlan::Native(_) => panic!("custom collection should use Node fallback"),
    }

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn add_execution_plan_prefers_native_handler_for_converted_ecosystem_crates() {
    let root = temp_dir("swagger-native-package-plan");
    fs::create_dir_all(&root).unwrap();
    let plan = create_add_action_plan(AddActionRequest {
        library: "@nestjs/swagger".to_string(),
        skip_install: true,
        dry_run: false,
        project: None,
        source_root: Some("src".to_string()),
        extra_flags: Vec::new(),
        package_manager: PackageManager::Npm,
        configuration: Configuration::default(),
    });

    let execution = create_add_execution_plan(&plan, &[], &root)
        .expect("converted ecosystem package should not need node_modules schematics");

    assert_eq!(
        execution,
        AddExecutionPlan::Native(cli::add_action::AddNativeExecutionPlan {
            collection_name: "@nestjs/swagger".to_string(),
            source_root: "src".to_string(),
            extra_flags: Vec::new(),
            dry_run: false,
        })
    );

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn add_schematic_binary_resolution_reports_missing_runtime() {
    let root = temp_dir("missing-schematic-runner");
    fs::create_dir_all(&root).unwrap();

    let error = find_closest_schematics_binary(&root).unwrap_err();

    assert!(error.contains("'schematics' binary path could not be found"));
    assert!(error.contains(SCHEMATICS_CLI_RELATIVE_PATH));

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn info_action_warning_message_matches_nestrs_grouping() {
    let dependencies = vec![
        NestDependency {
            package_name: "@nestrs/core".to_string(),
            name: "core".to_string(),
            value: "1.2.3".to_string(),
        },
        NestDependency {
            package_name: "@nestrs/platform-ws".to_string(),
            name: "platform-ws".to_string(),
            value: "2.1.0".to_string(),
        },
        NestDependency {
            package_name: "@nestrs/test1".to_string(),
            name: "test1".to_string(),
            value: "3.0.0".to_string(),
        },
    ];

    let warnings = build_nest_versions_warning_message(&dependencies);

    assert_eq!(warnings.len(), 2);
    assert_eq!(warnings["2"][0].package_name, "@nestrs/platform-ws");
    assert_eq!(warnings["1"][0].package_name, "@nestrs/core");
}

fn temp_dir(name: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("nestrs-{name}-{stamp}"))
}

#[test]
fn info_action_plan_collects_formats_and_warns_about_nestrs_versions() {
    let plan = create_info_action_plan(
        SystemInformation {
            os_version: "Windows 10.0".to_string(),
            node_version: "v20.11.0".to_string(),
        },
        PackageManagerInformation {
            name: "NPM".to_string(),
            version: Some("10.0.0".to_string()),
        },
        "11.0.21",
        &[
            PackageJsonDependency {
                package_name: "@nestrs/core".to_string(),
                declared_version: "^11.0.0".to_string(),
                resolved_version: Some("11.0.1".to_string()),
            },
            PackageJsonDependency {
                package_name: "@nestrs/common".to_string(),
                declared_version: "~10.0.0".to_string(),
                resolved_version: None,
            },
            PackageJsonDependency {
                package_name: "serde".to_string(),
                declared_version: "5.9.3".to_string(),
                resolved_version: None,
            },
        ],
    );

    assert_eq!(plan.cli_version, "11.0.21");
    assert_eq!(plan.nest_dependencies.len(), 2);
    assert!(plan.nest_dependencies[0].name.ends_with(" :"));
    assert!(plan.warnings.contains_key("11"));
    assert!(plan.warnings.contains_key("10"));
}
