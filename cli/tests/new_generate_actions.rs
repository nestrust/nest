use std::collections::BTreeMap;
use std::path::PathBuf;

use cli::commands::{Input, InputOptions, InputValue};
use cli::configuration::{Configuration, GenerateOptions, GenerateSpec, ProjectConfiguration};
use cli::generate_action::{
    GenerateActionPlanOptions, build_generate_action_plan, should_ask_for_project,
};
use cli::new_action::{NewActionMissingInformation, build_new_action_plan};
use cli::package_managers::PackageManager;

fn string_input(name: &str, value: &str) -> Input {
    Input::new(name, Some(InputValue::String(value.to_string())))
}

fn bool_input(name: &str, value: bool) -> Input {
    Input::new(name, Some(InputValue::Bool(value)))
}

#[test]
fn new_action_builds_application_plan_and_post_generation_commands() {
    let inputs = vec![string_input("name", "Cats API")];
    let options = vec![
        string_input("packageManager", "pnpm"),
        string_input("language", "Rust"),
        string_input("collection", "@nestrs/schematics"),
        bool_input("strict", true),
        bool_input("dry-run", false),
        bool_input("skip-git", false),
        bool_input("skip-install", false),
    ];

    let plan = build_new_action_plan(&inputs, &options, "D:/workspace").expect("new plan");

    assert_eq!(plan.collection, "@nestrs/schematics");
    assert_eq!(plan.schematic, "application");
    assert_eq!(plan.project_directory, PathBuf::from("cats-api"));
    assert_eq!(plan.package_manager, Some(PackageManager::Pnpm));
    assert_eq!(
        plan.schematic_command,
        "@nestrs/schematics:application --name=cats-api --package-manager=\"pnpm\" --language=\"Rust\" --collection=\"@nestrs/schematics\" --strict --no-dry-run --no-skip-git"
    );
    assert_eq!(
        plan.install_command
            .as_ref()
            .map(|command| command.raw_full_command()),
        Some("pnpm install --strict-peer-dependencies=false --reporter=silent".to_string())
    );
    assert_eq!(
        plan.initialize_git_command
            .as_ref()
            .map(|command| command.raw_full_command()),
        Some("git init".to_string())
    );
    assert!(plan.create_git_ignore);
    assert!(plan.git_ignore_content.is_some());
    assert!(plan.print_collective);
    assert!(plan.missing_information.is_empty());
}

#[test]
fn new_action_dry_run_suppresses_install_git_gitignore_and_collective() {
    let inputs = vec![string_input("name", "Dry Run App")];
    let options = vec![
        string_input("packageManager", "npm"),
        bool_input("dry-run", true),
        bool_input("skip-git", false),
        bool_input("skip-install", false),
    ];

    let plan = build_new_action_plan(&inputs, &options, ".").expect("new plan");

    assert!(plan.dry_run);
    assert!(plan.schematic_command.contains("--dry-run"));
    assert!(plan.install_command.is_none());
    assert!(plan.initialize_git_command.is_none());
    assert!(!plan.create_git_ignore);
    assert!(plan.git_ignore_content.is_none());
    assert!(!plan.print_collective);
}

#[test]
fn new_action_records_prompt_information_without_executing_prompts() {
    let inputs = vec![Input::new("name", None)];
    let options = vec![
        Input::new("packageManager", None),
        bool_input("skip-install", false),
    ];

    let plan = build_new_action_plan(&inputs, &options, ".").expect("new plan");

    assert_eq!(plan.project_directory, PathBuf::from("nest-app"));
    assert_eq!(
        plan.missing_information,
        vec![
            NewActionMissingInformation::Name,
            NewActionMissingInformation::PackageManager
        ]
    );
    assert!(plan.install_command.is_none());
}

#[test]
fn generate_action_builds_command_with_configuration_defaults() {
    let configuration = Configuration {
        language: "ts".to_string(),
        generate_options: GenerateOptions {
            spec: Some(GenerateSpec::BySchematic(BTreeMap::from([(
                "service".to_string(),
                false,
            )]))),
            flat: Some(true),
            spec_file_suffix: Some("test".to_string()),
            base_dir: Some("features".to_string()),
        },
        ..Configuration::default()
    };
    let inputs = vec![
        string_input("schematic", "service"),
        string_input("name", "Cats"),
        string_input("path", "domain/cats"),
        Input::with_options(
            "spec",
            Some(InputValue::Bool(true)),
            InputOptions {
                passed_as_input: false,
            },
        ),
        bool_input("flat", false),
        Input::new("specFileSuffix", None),
    ];

    let plan = build_generate_action_plan(
        &inputs,
        &configuration,
        GenerateActionPlanOptions::default(),
    )
    .expect("generate plan");

    assert_eq!(plan.collection, "@nestrs/schematics");
    assert_eq!(plan.schematic, "service");
    assert_eq!(plan.source_root, PathBuf::from("src").join("features"));
    assert!(!plan.spec);
    assert!(plan.flat);
    assert_eq!(plan.spec_file_suffix, "test");
    assert_eq!(
        plan.schematic_command,
        format!(
            "@nestrs/schematics:service --name=cats --path=domain/cats --language=\"ts\" --source-root=\"{}\" --no-spec --flat --spec-file-suffix=\"test\"",
            PathBuf::from("src").join("features").to_string_lossy()
        )
    );
}

#[test]
fn generate_action_uses_project_source_root_and_exposes_project_selection() {
    let mut configuration = Configuration {
        source_root: "apps/api/src".to_string(),
        ..Configuration::default()
    };
    configuration.projects = BTreeMap::from([
        (
            "api".to_string(),
            ProjectConfiguration {
                source_root: Some("apps/api/src".to_string()),
                ..ProjectConfiguration::default()
            },
        ),
        (
            "admin".to_string(),
            ProjectConfiguration {
                source_root: Some("apps/admin/src".to_string()),
                ..ProjectConfiguration::default()
            },
        ),
    ]);
    let inputs = vec![
        string_input("schematic", "controller"),
        string_input("name", "Users"),
        bool_input("spec", true),
        bool_input("flat", false),
        Input::new("specFileSuffix", None),
    ];

    assert!(should_ask_for_project("controller", &configuration, ""));

    let plan = build_generate_action_plan(
        &inputs,
        &configuration,
        GenerateActionPlanOptions {
            selected_project: Some("admin".to_string()),
        },
    )
    .expect("generate plan");

    assert_eq!(plan.source_root, PathBuf::from("apps/admin/src"));
    assert_eq!(
        plan.project_selection.as_ref().map(|selection| (
            selection.default_project_name.as_str(),
            selection.projects.clone()
        )),
        Some((
            "api [ Default ]",
            vec!["api [ Default ]".to_string(), "admin".to_string(),]
        ))
    );
    assert!(
        plan.schematic_command
            .contains("--source-root=\"apps/admin/src\"")
    );
}

#[test]
fn generate_action_preserves_explicit_cli_spec_and_flat_flags() {
    let configuration = Configuration {
        generate_options: GenerateOptions {
            spec: Some(GenerateSpec::Bool(false)),
            flat: Some(false),
            ..GenerateOptions::default()
        },
        ..Configuration::default()
    };
    let inputs = vec![
        string_input("schematic", "guard"),
        string_input("name", "Auth"),
        Input::with_options(
            "spec",
            Some(InputValue::Bool(true)),
            InputOptions {
                passed_as_input: true,
            },
        ),
        bool_input("flat", true),
        string_input("specFileSuffix", "e2e-spec"),
    ];

    let plan = build_generate_action_plan(
        &inputs,
        &configuration,
        GenerateActionPlanOptions::default(),
    )
    .expect("generate plan");

    assert!(plan.spec);
    assert!(plan.flat);
    assert_eq!(plan.spec_file_suffix, "e2e-spec");
    assert!(plan.schematic_command.contains("--spec"));
    assert!(plan.schematic_command.contains("--flat"));
    assert!(
        plan.schematic_command
            .contains("--spec-file-suffix=\"e2e-spec\"")
    );
}
