use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use cli::compiler::{
    BuildCommand, BuildPlanRequest, BuilderVariant, CompilerCommandOptions, ConfigValue,
    create_build_plan,
    defaults::swc_defaults::{
        SourceCompilerOptions, SwcSourceMaps, convert_path, swc_defaults_factory,
    },
    defaults::webpack_defaults::{WebpackPluginPlan, webpack_defaults_factory},
    get_builder, get_tsc_config_path, get_value_of_path, get_webpack_config_path,
    helpers::copy_path_resolve::{copy_path_resolve, deal_with},
    hooks::tsconfig_paths_hook::tsconfig_paths_before_hook_factory,
    plugins::plugins_loader::{PLUGIN_ENTRY_FILENAME, PluginsLoader},
};
use cli::configuration::{
    Asset, AssetEntry, Builder, CompilerOptions, Configuration, Plugin, ProjectConfiguration,
    SwcBuilderOptions, TscBuilderOptions, WebpackBuilderOptions,
};

#[test]
fn get_value_of_path_reads_quoted_keys_with_dots() {
    let mut leaf = BTreeMap::new();
    leaf.insert(
        "entryFile".to_string(),
        ConfigValue::String("main".to_string()),
    );

    let mut projects = BTreeMap::new();
    projects.insert("api.v1".to_string(), ConfigValue::Object(leaf));

    let mut root = BTreeMap::new();
    root.insert("projects".to_string(), ConfigValue::Object(projects));

    assert_eq!(
        get_value_of_path(&root, "projects.\"api.v1\".entryFile"),
        Some(&ConfigValue::String("main".to_string()))
    );
    assert_eq!(
        get_value_of_path(&root, "projects.\"api.v2\".entryFile"),
        None
    );
}

#[test]
fn builder_selection_uses_upstream_priority() {
    let compiler_options = CompilerOptions {
        builder: Builder::Swc(SwcBuilderOptions::default()),
        ..CompilerOptions::default()
    };

    assert_eq!(
        get_builder(&CompilerCommandOptions::default(), &compiler_options),
        BuilderVariant::Swc
    );
    assert_eq!(
        get_builder(
            &CompilerCommandOptions {
                builder: Some(BuilderVariant::Tsc),
                ..CompilerCommandOptions::default()
            },
            &compiler_options,
        ),
        BuilderVariant::Tsc
    );
    assert_eq!(
        get_builder(
            &CompilerCommandOptions {
                webpack: Some(true),
                builder: Some(BuilderVariant::Swc),
                ..CompilerCommandOptions::default()
            },
            &compiler_options,
        ),
        BuilderVariant::Webpack
    );
}

#[test]
fn config_path_selection_matches_build_action_priority() {
    let compiler_options = CompilerOptions {
        ts_config_path: Some("tsconfig.build.json".to_string()),
        webpack_config_path: Some("webpack.legacy.js".to_string()),
        builder: Builder::Webpack(WebpackBuilderOptions {
            config_path: Some("webpack.builder.js".to_string()),
        }),
        ..CompilerOptions::default()
    };

    assert_eq!(
        get_tsc_config_path(&CompilerCommandOptions::default(), &compiler_options),
        PathBuf::from("tsconfig.build.json")
    );
    assert_eq!(
        get_tsc_config_path(
            &CompilerCommandOptions {
                path: Some("tsconfig.cli.json".to_string()),
                ..CompilerCommandOptions::default()
            },
            &compiler_options,
        ),
        PathBuf::from("tsconfig.cli.json")
    );
    assert_eq!(
        get_webpack_config_path(&CompilerCommandOptions::default(), &compiler_options),
        Some(PathBuf::from("webpack.legacy.js"))
    );
    assert_eq!(
        get_webpack_config_path(
            &CompilerCommandOptions {
                webpack_path: Some("webpack.cli.js".to_string()),
                ..CompilerCommandOptions::default()
            },
            &compiler_options,
        ),
        Some(PathBuf::from("webpack.cli.js"))
    );
}

#[test]
fn tsc_builder_config_path_is_used_before_default_tsconfig() {
    let compiler_options = CompilerOptions {
        builder: Builder::Tsc(TscBuilderOptions {
            config_path: Some("tsconfig.app.json".to_string()),
        }),
        ..CompilerOptions::default()
    };

    assert_eq!(
        get_tsc_config_path(&CompilerCommandOptions::default(), &compiler_options),
        PathBuf::from("tsconfig.app.json")
    );
}

#[test]
fn build_plan_constructs_resolved_inputs_and_watch_assets() {
    let compiler_options = CompilerOptions {
        builder: Builder::Swc(SwcBuilderOptions {
            out_dir: Some("build".to_string()),
            ..SwcBuilderOptions::default()
        }),
        assets: vec![
            Asset::Glob("**/*.graphql".to_string()),
            Asset::Entry(AssetEntry {
                include: Some("public/**/*".to_string()),
                out_dir: Some("build/public".to_string()),
                watch_assets: Some(true),
                ..AssetEntry::default()
            }),
        ],
        delete_out_dir: Some(true),
        manual_restart: true,
        ..CompilerOptions::default()
    };

    let plan = create_build_plan(BuildPlanRequest {
        cwd: PathBuf::from("workspace"),
        command: BuildCommand {
            apps: vec!["api".to_string()],
            options: CompilerCommandOptions {
                watch: Some(true),
                watch_assets: Some(false),
                type_check: Some(true),
                ..CompilerCommandOptions::default()
            },
        },
        project: ProjectConfiguration {
            root: Some("apps/api".to_string()),
            source_root: Some("apps/api/src".to_string()),
            entry_file: Some("server".to_string()),
            ..ProjectConfiguration::default()
        },
        compiler_options,
        ts_build_info_file: Some(PathBuf::from("build/.tsbuildinfo")),
    });

    assert_eq!(plan.inputs.builder, BuilderVariant::Swc);
    assert_eq!(plan.inputs.source_root, PathBuf::from("apps/api/src"));
    assert_eq!(plan.inputs.entry_file, "server");
    assert_eq!(plan.inputs.output_dir, PathBuf::from("build"));
    assert!(plan.inputs.type_check);
    assert_eq!(plan.inputs.assets.len(), 2);
    assert!(!plan.inputs.assets[0].watch_assets);
    assert!(plan.inputs.assets[1].watch_assets);
    assert_eq!(
        plan.inputs
            .output_cleanup
            .as_ref()
            .map(|cleanup| cleanup.ts_build_info_file.clone()),
        Some(Some(PathBuf::from("build/.tsbuildinfo")))
    );
    assert_eq!(
        plan.watch.as_ref().map(|watch| watch.manual_restart),
        Some(true)
    );
    assert_eq!(plan.asset_deletes_on_unlink.len(), 1);
}

#[test]
fn copy_path_resolve_matches_copyfiles_up_depth_rules() {
    assert_eq!(
        deal_with("apps/api/src/schema.graphql", 2).unwrap(),
        PathBuf::from("src/schema.graphql")
    );
    assert_eq!(
        copy_path_resolve("apps/api/src/schema.graphql", "dist", 2).unwrap(),
        PathBuf::from("dist/src/schema.graphql")
    );
    assert!(copy_path_resolve("schema.graphql", "dist", 2).is_err());
}

#[test]
fn swc_defaults_preserve_upstream_cli_and_ts_option_mapping() {
    let mut paths = BTreeMap::new();
    paths.insert("@app/*".to_string(), vec!["src/*".to_string()]);
    let defaults = swc_defaults_factory(
        Some(&SourceCompilerOptions {
            source_map: Some(false),
            inline_source_map: Some(true),
            out_dir: Some(r"C:\workspace\dist".to_string()),
            root_dir: None,
            base_url: Some(".".to_string()),
            paths,
        }),
        Some(&Configuration {
            source_root: "lib".to_string(),
            compiler_options: CompilerOptions {
                builder: Builder::Swc(SwcBuilderOptions {
                    extensions: vec![".ts".to_string(), ".tsx".to_string()],
                    quiet: Some(true),
                    ..SwcBuilderOptions::default()
                }),
                ..CompilerOptions::default()
            },
            ..Configuration::default()
        }),
    );

    assert_eq!(convert_path(r"\\?\C:\workspace\\dist"), "C:/workspace/dist");
    assert_eq!(
        defaults.swc_options.source_maps,
        Some(SwcSourceMaps::Inline)
    );
    assert_eq!(defaults.swc_options.module_type, "commonjs");
    assert_eq!(
        defaults.cli_options.out_dir,
        PathBuf::from("C:/workspace/dist")
    );
    assert_eq!(defaults.cli_options.filenames, vec![PathBuf::from("lib")]);
    assert_eq!(defaults.cli_options.extensions, vec![".ts", ".tsx"]);
    assert!(defaults.cli_options.quiet);
    assert!(defaults.cli_options.strip_leading_paths);
}

#[test]
fn webpack_defaults_switch_transpile_only_based_on_plugins() {
    let empty_plugins = cli::compiler::plugins::plugins_loader::MultiNestCompilerPlugins::default();
    let defaults = webpack_defaults_factory(
        "src",
        "src",
        "main",
        true,
        Some("tsconfig.build.json"),
        &empty_plugins,
    );

    assert_eq!(defaults.entry, PathBuf::from("src/main.ts"));
    assert_eq!(defaults.devtool, Some("inline-source-map".to_string()));
    assert!(defaults.module_rules[0].transpile_only);
    assert!(matches!(
        defaults.plugins.last(),
        Some(WebpackPluginPlan::ForkTsChecker { .. })
    ));

    let mut plugins = empty_plugins.clone();
    plugins.before_hooks.push(Default::default());
    let defaults_with_plugin =
        webpack_defaults_factory("src", "src", "main", false, Some("tsconfig.json"), &plugins);
    assert!(!defaults_with_plugin.module_rules[0].transpile_only);
    assert!(!matches!(
        defaults_with_plugin.plugins.last(),
        Some(WebpackPluginPlan::ForkTsChecker { .. })
    ));
}

#[test]
fn plugin_loader_records_ts_transformer_plugins_as_unresolved_for_rust_native_builds() {
    let root = unique_temp_dir("plugin-loader");
    let module_dir = root
        .join("node_modules")
        .join("@nestrs")
        .join("swagger")
        .join(PLUGIN_ENTRY_FILENAME);
    fs::create_dir_all(&module_dir).unwrap();
    fs::write(
        module_dir.join("index.js"),
        "exports.before = function before() {}; exports.ReadonlyVisitor = class {};",
    )
    .unwrap();

    let loader = PluginsLoader::new(&root);
    let plugins = loader
        .load(
            &[Plugin::Options(cli::configuration::PluginOptions {
                name: "@nestrs/swagger".to_string(),
                options: vec![BTreeMap::from([(
                    "introspectComments".to_string(),
                    true.into(),
                )])],
            })],
            Some(PathBuf::from("src")),
        )
        .unwrap();

    assert!(!plugins.is_any_plugin_registered());
    assert_eq!(plugins.unresolved_plugins, vec!["@nestrs/swagger"]);
    assert!(plugins.before_hooks.is_empty());
    assert!(plugins.readonly_visitors.is_empty());

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn tsconfig_paths_hook_rewrites_alias_to_relative_specifier() {
    let hook = tsconfig_paths_before_hook_factory(
        "apps/api",
        BTreeMap::from([("@app/*".to_string(), vec!["src/*".to_string()])]),
    );

    assert_eq!(
        hook.rewrite_module_specifier("apps/api/src/main.ts", "@app/users/service"),
        Some("./users/service".to_string())
    );
    assert_eq!(
        hook.rewrite_module_specifier("apps/api/src/main.ts", "./local"),
        None
    );
}

fn unique_temp_dir(prefix: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("nestrs-{prefix}-{nanos}"))
}
