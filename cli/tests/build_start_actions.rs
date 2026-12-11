use std::collections::BTreeMap;
use std::path::PathBuf;

use cli::build_action::{BuildActionPlanRequest, create_build_action_plan};
use cli::commands::{Input, InputValue};
use cli::configuration::{
    Asset, AssetEntry, Builder, CompilerOptions, Configuration, ProjectConfiguration,
    SwcBuilderOptions, TscBuilderOptions,
};
use cli::start_action::{DebugFlag, StartActionPlanRequest, create_start_action_plan};

#[test]
fn build_action_builds_all_projects_when_all_flag_is_set() {
    let mut projects = BTreeMap::new();
    projects.insert(
        "api".to_string(),
        ProjectConfiguration {
            source_root: Some("apps/api/src".to_string()),
            entry_file: Some("server".to_string()),
            compiler_options: Some(CompilerOptions {
                builder: Builder::Swc(SwcBuilderOptions {
                    out_dir: Some("build/api".to_string()),
                    ..SwcBuilderOptions::default()
                }),
                assets: vec![Asset::Entry(AssetEntry {
                    glob: "**/*.graphql".to_string(),
                    watch_assets: Some(true),
                    ..AssetEntry::default()
                })],
                manual_restart: true,
                ..CompilerOptions::default()
            }),
            ..ProjectConfiguration::default()
        },
    );
    projects.insert(
        "worker".to_string(),
        ProjectConfiguration {
            source_root: Some("apps/worker/src".to_string()),
            ..ProjectConfiguration::default()
        },
    );

    let plan = create_build_action_plan(BuildActionPlanRequest {
        cwd: PathBuf::from("workspace"),
        configuration: Configuration {
            projects,
            ..Configuration::default()
        },
        command_inputs: vec![],
        command_options: vec![
            input("all", Some(InputValue::Bool(true))),
            input("watch", Some(InputValue::Bool(true))),
            input("watchAssets", Some(InputValue::Bool(false))),
            input("preserveWatchOutput", Some(InputValue::Bool(true))),
            input(
                "config",
                Some(InputValue::String("nestrs-cli.json".to_string())),
            ),
        ],
        ts_build_info_file: Some(PathBuf::from("build/.tsbuildinfo")),
    })
    .expect("build action plan should be created");

    assert_eq!(
        plan.app_names,
        vec![Some("api".to_string()), Some("worker".to_string())]
    );
    assert_eq!(plan.config_file_name, Some("nestrs-cli.json".to_string()));
    assert!(plan.watch_mode);
    assert!(!plan.watch_assets_mode);

    let api = &plan.project_plans[0].build_plan;
    assert_eq!(api.inputs.output_dir, PathBuf::from("build/api"));
    assert_eq!(api.inputs.source_root, PathBuf::from("apps/api/src"));
    assert_eq!(api.inputs.entry_file, "server");
    assert_eq!(
        api.watch.as_ref().map(|watch| watch.manual_restart),
        Some(true)
    );
    assert_eq!(
        api.watch.as_ref().map(|watch| watch.preserve_watch_output),
        Some(true)
    );
    assert_eq!(api.asset_deletes_on_unlink.len(), 1);
}

#[test]
fn build_action_uses_default_project_when_no_apps_are_provided() {
    let plan = create_build_action_plan(BuildActionPlanRequest {
        cwd: PathBuf::from("workspace"),
        configuration: Configuration {
            source_root: "src/custom".to_string(),
            entry_file: "bootstrap".to_string(),
            compiler_options: CompilerOptions {
                builder: Builder::Tsc(TscBuilderOptions {
                    config_path: Some("tsconfig.app.json".to_string()),
                }),
                delete_out_dir: Some(true),
                ..CompilerOptions::default()
            },
            ..Configuration::default()
        },
        command_inputs: vec![],
        command_options: vec![input("typeCheck", Some(InputValue::Bool(true)))],
        ts_build_info_file: None,
    })
    .expect("build action plan should be created");

    assert_eq!(plan.app_names, vec![None]);
    assert_eq!(
        plan.project_plans[0].build_plan.inputs.entry_file,
        "bootstrap"
    );
    assert_eq!(
        plan.project_plans[0].build_plan.inputs.source_root,
        PathBuf::from("src/custom")
    );
    assert_eq!(plan.type_check_warnings.len(), 1);
}

#[test]
fn start_action_plans_build_and_child_process_spawn_data() {
    let plan = create_start_action_plan(StartActionPlanRequest {
        cwd: PathBuf::from("workspace"),
        configuration: Configuration {
            compiler_options: CompilerOptions {
                builder: Builder::Swc(SwcBuilderOptions {
                    out_dir: Some("build".to_string()),
                    ..SwcBuilderOptions::default()
                }),
                ..CompilerOptions::default()
            },
            ..Configuration::default()
        },
        command_inputs: vec![input("app", Some(InputValue::String("api".to_string())))],
        command_options: vec![
            input("watch", Some(InputValue::Bool(true))),
            input(
                "debug",
                Some(InputValue::String("127.0.0.1:9229".to_string())),
            ),
            input(
                "sourceRoot",
                Some(InputValue::String("apps/api/src".to_string())),
            ),
            input("entryFile", Some(InputValue::String("server".to_string()))),
            input("exec", Some(InputValue::String("node".to_string()))),
            input("shell", Some(InputValue::Bool(false))),
            input(
                "envFile",
                Some(InputValue::StringList(vec![
                    ".env".to_string(),
                    ".env.local".to_string(),
                ])),
            ),
        ],
        extra_flags: vec!["{\"foo\":\"bar\"}".to_string()],
        ts_build_info_file: None,
    })
    .expect("start action plan should be created");

    assert_eq!(plan.app_name, Some("api".to_string()));
    assert!(plan.build_plan.watch_mode);
    assert_eq!(plan.process_plan.entry_file, "server");
    assert_eq!(plan.process_plan.source_root, "apps/api/src");
    assert_eq!(
        plan.process_plan.debug_flag,
        Some(DebugFlag::InspectAddress("127.0.0.1:9229".to_string()))
    );
    assert!(!plan.process_plan.shell);
    assert_eq!(
        plan.process_plan.source_root_output,
        PathBuf::from("build")
            .join("apps")
            .join("api")
            .join("src")
            .join("server")
    );
    assert_eq!(
        plan.process_plan.manifest_path,
        Some(PathBuf::from("apps").join("api").join("Cargo.toml"))
    );
    assert_eq!(
        plan.process_plan.source_root_command.command,
        "run --manifest-path apps\\api\\Cargo.toml -- \"{\\\"foo\\\":\\\"bar\\\"}\""
    );
    assert_eq!(
        plan.process_plan.source_root_command.cwd,
        Some(PathBuf::from("workspace"))
    );
    assert!(plan.process_plan.restart.kill_previous_process_on_success);
}

fn input(name: &str, value: Option<InputValue>) -> Input {
    Input::new(name, value)
}
