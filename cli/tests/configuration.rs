use cli::configuration::{
    Builder, Configuration, DEFAULT_COLLECTION, DEFAULT_ENTRY_FILE, DEFAULT_EXEC, DEFAULT_LANGUAGE,
    DEFAULT_SOURCE_ROOT, load_configuration, load_configuration_file, parse_configuration,
};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn default_load_returns_nestrs_defaults() {
    let directory = temp_directory("default-load");

    let configuration = load_configuration(&directory).expect("configuration should load");

    assert_default_configuration(&configuration);

    fs::remove_dir_all(directory).expect("temporary directory should be removed");
}

#[test]
fn explicit_file_load_merges_file_with_defaults() {
    let directory = temp_directory("explicit-file");
    let file_path = directory.join("nest-cli.secondary.config.json");
    fs::write(
        &file_path,
        r#"{
            "language": "rs",
            "collection": "@nestrs/schematics",
            "entryFile": "secondary"
        }"#,
    )
    .expect("configuration fixture should be written");

    let configuration = load_configuration_file(file_path).expect("configuration should load");

    assert_eq!(configuration.entry_file, "secondary");
    assert_eq!(configuration.source_root, DEFAULT_SOURCE_ROOT);
    assert_eq!(configuration.exec, DEFAULT_EXEC);
    assert!(!configuration.compiler_options.webpack);

    fs::remove_dir_all(directory).expect("temporary directory should be removed");
}

#[test]
fn nested_compiler_options_merge_preserves_defaults() {
    let configuration = parse_configuration(
        r#"{
            "entryFile": "worker",
            "compilerOptions": {
                "webpack": true,
                "deleteOutDir": true
            }
        }"#,
    )
    .expect("configuration should parse");

    assert_eq!(configuration.entry_file, "worker");
    assert!(configuration.compiler_options.webpack);
    assert_eq!(configuration.compiler_options.delete_out_dir, Some(true));
    assert!(!configuration.compiler_options.manual_restart);
    assert!(configuration.compiler_options.assets.is_empty());
    assert!(configuration.compiler_options.plugins.is_empty());
    assert_eq!(configuration.compiler_options.builder, Builder::Cargo);
}

#[test]
fn missing_default_configuration_file_returns_defaults() {
    let directory = temp_directory("missing-default-file");

    let configuration = load_configuration(&directory).expect("configuration should load");

    assert_default_configuration(&configuration);

    fs::remove_dir_all(directory).expect("temporary directory should be removed");
}

fn assert_default_configuration(configuration: &Configuration) {
    assert_eq!(configuration.language, DEFAULT_LANGUAGE);
    assert_eq!(configuration.collection, DEFAULT_COLLECTION);
    assert_eq!(configuration.source_root, DEFAULT_SOURCE_ROOT);
    assert_eq!(configuration.entry_file, DEFAULT_ENTRY_FILE);
    assert_eq!(configuration.exec, DEFAULT_EXEC);
    assert!(!configuration.monorepo);
    assert!(configuration.projects.is_empty());
    assert!(!configuration.compiler_options.webpack);
    assert!(!configuration.compiler_options.manual_restart);
    assert!(configuration.compiler_options.assets.is_empty());
    assert!(configuration.compiler_options.plugins.is_empty());
}

fn temp_directory(name: &str) -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be after Unix epoch")
        .as_nanos();
    let directory = std::env::temp_dir().join(format!("cli-{name}-{unique}"));
    fs::create_dir_all(&directory).expect("temporary directory should be created");
    directory
}
