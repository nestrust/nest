use schematics::{
    DEFAULT_LANGUAGE, DEFAULT_SPEC_FILE_SUFFIX, GenerateOptions, GeneratedFile, generate,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn options(schematic: &str, name: &str) -> GenerateOptions {
    GenerateOptions {
        schematic: schematic.to_string(),
        name: name.to_string(),
        path: Some(PathBuf::from("src")),
        language: DEFAULT_LANGUAGE.to_string(),
        spec: true,
        flat: false,
        spec_file_suffix: DEFAULT_SPEC_FILE_SUFFIX.to_string(),
        extra: BTreeMap::new(),
    }
}

fn generated_map(files: &[GeneratedFile], root: &Path) -> BTreeMap<String, String> {
    files
        .iter()
        .map(|file| {
            (
                file.path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/"),
                file.contents.replace("\r\n", "\n"),
            )
        })
        .collect()
}

#[test]
fn generates_controller_rs_with_spec() {
    let root = std::env::temp_dir().join("nestrs-controller-rs");
    let files = generate(options("controller", "Cats"), &root).unwrap();
    let actual = generated_map(&files, &root);

    assert!(actual.contains_key("src/cats/cats_controller.rs"));
    assert!(actual.contains_key("src/cats/cats_controller_spec.rs"));
    assert!(actual["src/cats/cats_controller.rs"].contains("pub struct CatsController"));
}

#[test]
fn generates_service_without_spec() {
    let root = std::env::temp_dir().join("nestrs-service-rs");
    let mut opts = options("service", "audit-log");
    opts.spec = false;
    let actual = generated_map(&generate(opts, &root).unwrap(), &root);

    assert!(actual.contains_key("src/audit-log/audit_log_service.rs"));
    assert!(!actual.keys().any(|path| path.contains(".spec.")));
    assert!(actual["src/audit-log/audit_log_service.rs"].contains("pub struct AuditLogService"));
}

#[test]
fn resolves_controller_alias_and_flat_module() {
    let root = std::env::temp_dir().join("nestrs-alias-rs");
    let mut alias = options("co", "health");
    alias.spec = false;
    let alias_files = generated_map(&generate(alias, &root).unwrap(), &root);
    assert!(alias_files.contains_key("src/health/health_controller.rs"));

    let mut module = options("module", "AdminPanel");
    module.path = Some(PathBuf::from("features/auth"));
    module.flat = true;
    let module_files = generated_map(&generate(module, &root).unwrap(), &root);
    assert!(module_files.contains_key("features/auth/admin_panel_module.rs"));
}
