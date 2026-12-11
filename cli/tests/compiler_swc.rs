use std::path::PathBuf;

use cli::compiler::{
    BuildCommand, BuildPlanRequest, CompilerCommandOptions, SwcTypeCheckerPlan, create_build_plan,
};
use cli::configuration::{
    Builder, CompilerOptions, ProjectConfiguration, SwcBuilderOptions, TscBuilderOptions,
};

#[test]
fn swc_plan_uses_upstream_cli_defaults() {
    let plan = create_build_plan(BuildPlanRequest {
        cwd: PathBuf::from("workspace"),
        command: BuildCommand {
            apps: Vec::new(),
            options: CompilerCommandOptions::default(),
        },
        project: ProjectConfiguration {
            source_root: Some("lib".to_string()),
            ..ProjectConfiguration::default()
        },
        compiler_options: CompilerOptions {
            builder: Builder::Swc(SwcBuilderOptions::default()),
            ..CompilerOptions::default()
        },
        ts_build_info_file: None,
    });

    let swc = plan.inputs.swc.expect("swc plan");

    assert_eq!(swc.swcrc_path, None);
    assert_eq!(swc.cli_options.out_dir, PathBuf::from("dist"));
    assert_eq!(swc.cli_options.filenames, vec![PathBuf::from("lib")]);
    assert!(!swc.cli_options.sync);
    assert_eq!(swc.cli_options.extensions, vec![".js", ".ts"]);
    assert!(!swc.cli_options.copy_files);
    assert!(!swc.cli_options.include_dotfiles);
    assert!(!swc.cli_options.quiet);
    assert!(!swc.cli_options.watch);
    assert_eq!(swc.type_checker, None);
    assert_eq!(swc.watch, None);
}

#[test]
fn swc_plan_preserves_builder_option_overrides() {
    let plan = create_build_plan(BuildPlanRequest {
        cwd: PathBuf::from("workspace"),
        command: BuildCommand {
            apps: Vec::new(),
            options: CompilerCommandOptions::default(),
        },
        project: ProjectConfiguration::default(),
        compiler_options: CompilerOptions {
            builder: Builder::Swc(SwcBuilderOptions {
                swcrc_path: Some("config/.swcrc".to_string()),
                out_dir: Some("build".to_string()),
                filenames: vec!["src".to_string(), "worker".to_string()],
                sync: Some(true),
                extensions: vec![".ts".to_string(), ".tsx".to_string()],
                copy_files: Some(true),
                include_dotfiles: Some(true),
                quiet: Some(true),
            }),
            ..CompilerOptions::default()
        },
        ts_build_info_file: None,
    });

    let swc = plan.inputs.swc.expect("swc plan");

    assert_eq!(swc.swcrc_path, Some(PathBuf::from("config/.swcrc")));
    assert_eq!(swc.cli_options.out_dir, PathBuf::from("build"));
    assert_eq!(
        swc.cli_options.filenames,
        vec![PathBuf::from("src"), PathBuf::from("worker")]
    );
    assert!(swc.cli_options.sync);
    assert_eq!(swc.cli_options.extensions, vec![".ts", ".tsx"]);
    assert!(swc.cli_options.copy_files);
    assert!(swc.cli_options.include_dotfiles);
    assert!(swc.cli_options.quiet);
}

#[test]
fn swc_non_watch_type_check_uses_type_checker_host() {
    let plan = create_build_plan(BuildPlanRequest {
        cwd: PathBuf::from("workspace"),
        command: BuildCommand {
            apps: vec!["api".to_string()],
            options: CompilerCommandOptions {
                path: Some("tsconfig.build.json".to_string()),
                type_check: Some(true),
                ..CompilerCommandOptions::default()
            },
        },
        project: ProjectConfiguration {
            source_root: Some("apps/api/src".to_string()),
            ..ProjectConfiguration::default()
        },
        compiler_options: CompilerOptions {
            builder: Builder::Swc(SwcBuilderOptions {
                out_dir: Some("dist/apps/api".to_string()),
                ..SwcBuilderOptions::default()
            }),
            ..CompilerOptions::default()
        },
        ts_build_info_file: None,
    });

    let swc = plan.inputs.swc.expect("swc plan");

    assert_eq!(
        swc.type_checker,
        Some(SwcTypeCheckerPlan::TypeCheckerHost(
            cli::compiler::SwcTypeCheckerHostPlan {
                ts_config_path: PathBuf::from("tsconfig.build.json"),
                output_dir: PathBuf::from("dist/apps/api"),
                watch: false,
            },
        ))
    );
}

#[test]
fn swc_watch_type_check_uses_forked_type_checker_and_watchers() {
    let plan = create_build_plan(BuildPlanRequest {
        cwd: PathBuf::from("workspace"),
        command: BuildCommand {
            apps: vec!["api".to_string()],
            options: CompilerCommandOptions {
                watch: Some(true),
                type_check: Some(true),
                ..CompilerCommandOptions::default()
            },
        },
        project: ProjectConfiguration {
            source_root: Some("apps/api/src".to_string()),
            ..ProjectConfiguration::default()
        },
        compiler_options: CompilerOptions {
            builder: Builder::Swc(SwcBuilderOptions {
                extensions: vec![".ts".to_string()],
                ..SwcBuilderOptions::default()
            }),
            ..CompilerOptions::default()
        },
        ts_build_info_file: None,
    });

    let swc = plan.inputs.swc.expect("swc plan");
    let watch = swc.watch.expect("watch plan");

    assert!(swc.cli_options.watch);
    assert_eq!(
        swc.type_checker,
        Some(SwcTypeCheckerPlan::ForkedTypeChecker(
            cli::compiler::SwcForkedTypeCheckerPlan {
                ts_config_path: PathBuf::from("tsconfig.json"),
                app_name: Some("api".to_string()),
                source_root: PathBuf::from("apps/api/src"),
                watch: true,
            },
        ))
    );
    assert_eq!(
        watch.watch_files_in_src_dir.src_dir,
        Some(PathBuf::from("apps/api/src"))
    );
    assert_eq!(watch.watch_files_in_src_dir.extensions, vec![".ts"]);
    assert!(watch.watch_files_in_src_dir.ignore_initial);
    assert_eq!(
        watch
            .watch_files_in_src_dir
            .await_write_finish_stability_threshold_ms,
        50
    );
    assert_eq!(watch.watch_files_in_out_dir.out_dir, PathBuf::from("dist"));
    assert_eq!(watch.watch_files_in_out_dir.extensions, vec![".js", ".mjs"]);
    assert_eq!(watch.watch_files_in_out_dir.debounce_ms, 150);
}

#[test]
fn non_swc_builder_does_not_create_swc_plan() {
    let plan = create_build_plan(BuildPlanRequest {
        cwd: PathBuf::from("workspace"),
        command: BuildCommand {
            apps: Vec::new(),
            options: CompilerCommandOptions::default(),
        },
        project: ProjectConfiguration::default(),
        compiler_options: CompilerOptions {
            builder: Builder::Tsc(TscBuilderOptions::default()),
            ..CompilerOptions::default()
        },
        ts_build_info_file: None,
    });

    assert_eq!(plan.inputs.swc, None);
}
