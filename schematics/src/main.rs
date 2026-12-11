use schematics::factories::{
    AngularAppOptions, ApplicationOptions, ConfigurationOptions, FactoryKind, LibraryOptions,
    SubAppOptions,
};
use schematics::generators::{
    generate_angular_app, generate_application, generate_configuration, generate_library,
    generate_sub_app,
};
use schematics::{
    DEFAULT_LANGUAGE, DEFAULT_SPEC_FILE_SUFFIX, GenerateOptions, Result, generate,
    write_generated_files,
};
use std::collections::BTreeMap;
use std::env;
use std::path::PathBuf;

fn main() -> Result<()> {
    let mut args = env::args().skip(1);
    let command = args.next().unwrap_or_default();
    if command != "generate" && command != "g" {
        eprintln!(
            "Usage: schematics generate <schematic> <name> [--path <path>] [--language rs] [--flat] [--no-spec] [--key value]"
        );
        return Ok(());
    }

    let schematic = args
        .next()
        .ok_or_else(|| "missing schematic name".to_string())?;
    let name = args.next();
    let mut path = None;
    let mut language = DEFAULT_LANGUAGE.to_string();
    let mut spec = true;
    let mut flat = false;
    let mut extra = BTreeMap::new();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--path" => path = args.next().map(PathBuf::from),
            "--language" => {
                language = args
                    .next()
                    .ok_or_else(|| "--language requires a value".to_string())?;
            }
            "--flat" => flat = true,
            "--no-spec" => spec = false,
            key if key.starts_with("--") => {
                let value = args.next().unwrap_or_else(|| "true".to_string());
                extra.insert(key.trim_start_matches("--").to_string(), value);
            }
            _ => {}
        }
    }

    let output_root = env::current_dir()?;
    let files = match FactoryKind::from_schematic(&schematic) {
        Some(FactoryKind::Application) => generate_application(
            ApplicationOptions {
                name: required_name(name.clone(), "application")?,
                author: extra.remove("author"),
                description: extra.remove("description"),
                directory: path.or_else(|| extra.remove("directory").map(PathBuf::from)),
                strict: extra.remove("strict").and_then(|value| parse_bool(&value)),
                version: extra.remove("version"),
                language: Some(language),
                package_manager: extra
                    .remove("package-manager")
                    .or_else(|| extra.remove("packageManager")),
                dependencies: extra.remove("dependencies"),
                dev_dependencies: extra
                    .remove("dev-dependencies")
                    .or_else(|| extra.remove("devDependencies")),
                spec: Some(spec),
                spec_file_suffix: extra
                    .remove("spec-file-suffix")
                    .or_else(|| extra.remove("specFileSuffix")),
            },
            &output_root,
        )?,
        Some(FactoryKind::Configuration) => generate_configuration(
            ConfigurationOptions {
                project: path.or_else(|| name.clone().map(PathBuf::from)),
                language: Some(language),
                collection: extra.remove("collection"),
                source_root: extra
                    .remove("source-root")
                    .or_else(|| extra.remove("sourceRoot")),
            },
            &output_root,
        )?,
        Some(FactoryKind::Library) => generate_library(
            LibraryOptions {
                name: required_name(name.clone(), "library")?,
                prefix: extra.remove("prefix"),
                language: Some(language),
                path,
                root_dir: extra
                    .remove("root-dir")
                    .or_else(|| extra.remove("rootDir"))
                    .map(PathBuf::from),
            },
            &output_root,
        )?,
        Some(FactoryKind::SubApp) => generate_sub_app(
            SubAppOptions {
                name: name.clone(),
                language: Some(language),
                path,
                root_dir: extra
                    .remove("root-dir")
                    .or_else(|| extra.remove("rootDir"))
                    .map(PathBuf::from),
                source_root: extra
                    .remove("source-root")
                    .or_else(|| extra.remove("sourceRoot")),
                spec_file_suffix: extra
                    .remove("spec-file-suffix")
                    .or_else(|| extra.remove("specFileSuffix")),
            },
            &output_root,
        )?,
        Some(FactoryKind::AngularApp) => generate_angular_app(
            AngularAppOptions {
                init_app: extra
                    .remove("init-app")
                    .or_else(|| extra.remove("initApp"))
                    .and_then(|value| parse_bool(&value)),
                name: name.clone(),
            },
            &output_root,
        )?,
        _ => generate(
            GenerateOptions {
                schematic,
                name: required_name(name.clone(), "schematic")?,
                path,
                language,
                spec,
                flat,
                spec_file_suffix: DEFAULT_SPEC_FILE_SUFFIX.to_string(),
                extra,
            },
            &output_root,
        )?,
    };
    write_generated_files(&files)?;
    for file in files {
        println!("{}", file.path.display());
    }
    Ok(())
}

fn required_name(name: Option<String>, schematic: &str) -> Result<String> {
    name.ok_or_else(|| format!("missing generated artifact name for {schematic}").into())
}

fn parse_bool(value: &str) -> Option<bool> {
    match value {
        "true" | "1" | "yes" => Some(true),
        "false" | "0" | "no" => Some(false),
        _ => None,
    }
}
