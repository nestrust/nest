use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use cli::build_action::{BuildActionPlanRequest, create_build_action_plan};
use cli::build_executor::{
    build_watch_tick, create_build_execution_plan, create_build_watch_state, execute_build_plan,
    execute_build_watch_tick,
};
use cli::commands::{Input, InputValue};
use cli::configuration::{Asset, AssetEntry, CompilerOptions, Configuration, ProjectConfiguration};
use schematics::factories::ApplicationOptions;
use schematics::generators::write_application;

#[test]
fn build_executor_runs_cargo_build_for_generated_rust_project() {
    let root = unique_temp_dir("nestrs-build-generated");
    let files = write_application(
        ApplicationOptions {
            name: "Cats API".to_string(),
            author: None,
            description: None,
            directory: None,
            strict: None,
            version: None,
            language: Some("rs".to_string()),
            package_manager: None,
            dependencies: None,
            dev_dependencies: None,
            spec: None,
            spec_file_suffix: None,
        },
        &root,
    )
    .expect("application should be generated");
    assert!(files.iter().any(|file| file.path.ends_with("Cargo.toml")));

    let project_root = root.join("cats-api");
    let plan = create_build_action_plan(BuildActionPlanRequest {
        cwd: project_root.clone(),
        configuration: Configuration::default(),
        command_inputs: vec![],
        command_options: vec![],
        ts_build_info_file: None,
    })
    .expect("build action plan should be created");
    let mut execution_plan =
        create_build_execution_plan(&plan).expect("build execution plan should be created");

    assert_eq!(execution_plan.commands[0].binary, "cargo");
    assert_eq!(execution_plan.commands[0].command, "build");
    assert_eq!(execution_plan.commands[0].cwd, Some(project_root));

    execution_plan.commands[0].collect = true;
    execution_plan.commands[0]
        .execute()
        .expect("generated Rust project should cargo build");
}

#[test]
fn build_executor_uses_project_manifest_for_named_apps() {
    let mut projects = BTreeMap::new();
    projects.insert(
        "api".to_string(),
        ProjectConfiguration {
            root: Some(PathBuf::from("apps").join("api").display().to_string()),
            source_root: Some(
                PathBuf::from("apps")
                    .join("api")
                    .join("src")
                    .display()
                    .to_string(),
            ),
            ..ProjectConfiguration::default()
        },
    );

    let plan = create_build_action_plan(BuildActionPlanRequest {
        cwd: PathBuf::from("workspace"),
        configuration: Configuration {
            projects,
            ..Configuration::default()
        },
        command_inputs: vec![Input::new(
            "app",
            Some(InputValue::String("api".to_string())),
        )],
        command_options: vec![],
        ts_build_info_file: None,
    })
    .expect("build action plan should be created");
    let execution_plan =
        create_build_execution_plan(&plan).expect("build execution plan should be created");

    assert_eq!(execution_plan.commands.len(), 1);
    assert_eq!(
        execution_plan.commands[0].command,
        format!(
            "build --manifest-path {}",
            PathBuf::from("apps")
                .join("api")
                .join("Cargo.toml")
                .display()
        )
    );
    assert_eq!(
        execution_plan.commands[0].cwd,
        Some(PathBuf::from("workspace"))
    );
}

#[test]
fn build_executor_creates_watch_plan_for_sources_and_assets() {
    let project_root = unique_temp_dir("nestrs-build-watch-plan");
    write_file(&project_root.join("src").join("main.rs"), "fn main() {}\n");
    write_file(&project_root.join("public").join("logo.txt"), "logo\n");

    let plan = create_build_action_plan(BuildActionPlanRequest {
        cwd: project_root.clone(),
        configuration: Configuration {
            compiler_options: CompilerOptions {
                assets: vec![Asset::Entry(AssetEntry {
                    include: Some("public/**/*".to_string()),
                    ..AssetEntry::default()
                })],
                ..CompilerOptions::default()
            },
            ..Configuration::default()
        },
        command_inputs: vec![],
        command_options: vec![Input::new("watch", Some(InputValue::Bool(true)))],
        ts_build_info_file: None,
    })
    .expect("build action plan should be created");

    let execution_plan =
        create_build_execution_plan(&plan).expect("build execution plan should be created");
    let watch = execution_plan.watch.expect("watch plan should be created");

    assert_eq!(watch.projects.len(), 1);
    assert_eq!(watch.projects[0].project_index, 0);
    assert!(watch.projects[0].roots.contains(&project_root.join("src")));
    assert!(
        watch.projects[0]
            .roots
            .contains(&project_root.join("public"))
    );
    assert_eq!(execution_plan.commands[0].binary, "cargo");
    assert_eq!(execution_plan.commands[0].command, "build");
}

#[test]
fn build_executor_cleans_output_and_copies_assets() {
    let project_root = unique_temp_dir("nestrs-build-assets");
    write_file(
        &project_root.join("Cargo.toml"),
        r#"[package]
name = "asset-fixture"
version = "0.1.0"
edition = "2024"
"#,
    );
    write_file(&project_root.join("src").join("main.rs"), "fn main() {}\n");
    write_file(
        &project_root.join("src").join("schema.graphql"),
        "type Query { ok: Boolean }\n",
    );
    write_file(
        &project_root.join("src").join("nested").join("ignore.tmp"),
        "skip\n",
    );
    write_file(&project_root.join("public").join("logo.txt"), "logo\n");
    write_file(&project_root.join("dist").join("stale.txt"), "stale\n");
    write_file(&project_root.join("dist.tsbuildinfo"), "old build info\n");

    let plan = create_build_action_plan(BuildActionPlanRequest {
        cwd: project_root.clone(),
        configuration: Configuration {
            compiler_options: CompilerOptions {
                assets: vec![
                    Asset::Glob("**/*.graphql".to_string()),
                    Asset::Entry(AssetEntry {
                        include: Some("public/**/*".to_string()),
                        out_dir: Some("dist/public".to_string()),
                        ..AssetEntry::default()
                    }),
                    Asset::Entry(AssetEntry {
                        include: Some("src/**/*".to_string()),
                        exclude: Some("**/*.tmp".to_string()),
                        out_dir: Some("dist/flat".to_string()),
                        flat: Some(true),
                        ..AssetEntry::default()
                    }),
                ],
                delete_out_dir: Some(true),
                ..CompilerOptions::default()
            },
            ..Configuration::default()
        },
        command_inputs: vec![],
        command_options: vec![],
        ts_build_info_file: Some(PathBuf::from("dist.tsbuildinfo")),
    })
    .expect("build action plan should be created");
    let execution_plan =
        create_build_execution_plan(&plan).expect("build execution plan should be created");

    execute_build_plan(&execution_plan).expect("build should clean output and copy assets");

    assert!(!project_root.join("dist").join("stale.txt").exists());
    assert!(!project_root.join("dist.tsbuildinfo").exists());
    assert!(project_root.join("dist").join("schema.graphql").exists());
    assert!(
        project_root
            .join("dist")
            .join("public")
            .join("logo.txt")
            .exists()
    );
    assert!(
        project_root
            .join("dist")
            .join("flat")
            .join("main.rs")
            .exists()
    );
    assert!(
        !project_root
            .join("dist")
            .join("flat")
            .join("ignore.tmp")
            .exists()
    );
}

#[test]
fn build_watch_tick_rebuilds_when_source_file_changes() {
    let project_root = unique_temp_dir("nestrs-build-watch-change");
    let source_file = project_root.join("src").join("main.rs");
    write_file(&source_file, "fn main() {}\n");

    let plan = create_build_action_plan(BuildActionPlanRequest {
        cwd: project_root,
        configuration: Configuration::default(),
        command_inputs: vec![],
        command_options: vec![Input::new("watch", Some(InputValue::Bool(true)))],
        ts_build_info_file: None,
    })
    .expect("build action plan should be created");
    let execution_plan =
        create_build_execution_plan(&plan).expect("build execution plan should be created");
    let watch = execution_plan.watch.as_ref().expect("watch plan");
    let mut state = create_build_watch_state(watch).expect("watch state");
    let mut rebuilds = Vec::new();

    write_file(&source_file, "fn main() { println!(\"changed\"); }\n");

    let results = build_watch_tick(&execution_plan, &mut state, |project| {
        rebuilds.push(project.command.raw_full_command());
        Ok(())
    })
    .expect("watch tick should run");

    assert_eq!(results.len(), 1);
    assert!(results[0].changed);
    assert_eq!(rebuilds, vec!["cargo build".to_string()]);
}

#[test]
fn build_watch_tick_does_not_rebuild_without_changes() {
    let project_root = unique_temp_dir("nestrs-build-watch-unchanged");
    write_file(&project_root.join("src").join("main.rs"), "fn main() {}\n");

    let plan = create_build_action_plan(BuildActionPlanRequest {
        cwd: project_root,
        configuration: Configuration::default(),
        command_inputs: vec![],
        command_options: vec![Input::new("watch", Some(InputValue::Bool(true)))],
        ts_build_info_file: None,
    })
    .expect("build action plan should be created");
    let execution_plan =
        create_build_execution_plan(&plan).expect("build execution plan should be created");
    let watch = execution_plan.watch.as_ref().expect("watch plan");
    let mut state = create_build_watch_state(watch).expect("watch state");
    let mut rebuilds = 0;

    let results = build_watch_tick(&execution_plan, &mut state, |_| {
        rebuilds += 1;
        Ok(())
    })
    .expect("watch tick should run");

    assert_eq!(results.len(), 1);
    assert!(!results[0].changed);
    assert_eq!(rebuilds, 0);
}

#[test]
fn build_watch_tick_rebuilds_and_copies_changed_assets() {
    let project_root = unique_temp_dir("nestrs-build-watch-assets");
    write_file(
        &project_root.join("Cargo.toml"),
        r#"[package]
name = "watch-assets-fixture"
version = "0.1.0"
edition = "2024"
"#,
    );
    write_file(&project_root.join("src").join("main.rs"), "fn main() {}\n");
    let asset_file = project_root.join("public").join("logo.txt");
    write_file(&asset_file, "old logo\n");

    let plan = create_build_action_plan(BuildActionPlanRequest {
        cwd: project_root.clone(),
        configuration: Configuration {
            compiler_options: CompilerOptions {
                assets: vec![Asset::Entry(AssetEntry {
                    include: Some("public/**/*".to_string()),
                    out_dir: Some("dist/public".to_string()),
                    watch_assets: Some(true),
                    ..AssetEntry::default()
                })],
                ..CompilerOptions::default()
            },
            ..Configuration::default()
        },
        command_inputs: vec![],
        command_options: vec![Input::new("watch", Some(InputValue::Bool(true)))],
        ts_build_info_file: None,
    })
    .expect("build action plan should be created");
    let execution_plan =
        create_build_execution_plan(&plan).expect("build execution plan should be created");
    let watch = execution_plan.watch.as_ref().expect("watch plan");

    execute_build_plan(&execution_plan).expect("initial build should copy assets");
    let mut state = create_build_watch_state(watch).expect("watch state");

    write_file(&asset_file, "new logo with a different length\n");

    let results = execute_build_watch_tick(&execution_plan, &mut state)
        .expect("watch tick should rebuild and copy assets");

    assert_eq!(results.len(), 1);
    assert!(results[0].changed);
    assert_eq!(
        fs::read_to_string(project_root.join("dist").join("public").join("logo.txt"))
            .expect("copied asset should be readable"),
        "new logo with a different length\n"
    );
}

fn unique_temp_dir(name: &str) -> PathBuf {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time should be after epoch")
        .as_nanos();
    let root = std::env::temp_dir().join(format!("{name}-{}-{timestamp}", std::process::id()));
    if root.exists() {
        fs::remove_dir_all(&root).expect("stale temp directory should be removable");
    }
    fs::create_dir_all(&root).expect("temp directory should be created");
    root
}

fn write_file(path: &std::path::Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("parent directory should be created");
    }
    fs::write(path, content).expect("file should be written");
}
