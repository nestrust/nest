//! High-level generation entry points backed by the upstream factory transforms.

use std::path::Path;

use crate::factories::{
    AngularAppOptions, ApplicationOptions, ConfigurationOptions, LibraryOptions, SubAppOptions,
    transform_angular_app, transform_application, transform_configuration, transform_library,
    transform_sub_app,
};
use crate::{GeneratedFile, Result, generate, write_generated_files};

pub fn generate_application(
    options: ApplicationOptions,
    output_root: &Path,
) -> Result<Vec<GeneratedFile>> {
    generate(transform_application(options)?, output_root)
}

pub fn generate_configuration(
    options: ConfigurationOptions,
    output_root: &Path,
) -> Result<Vec<GeneratedFile>> {
    generate(transform_configuration(options)?, output_root)
}

pub fn generate_library(options: LibraryOptions, output_root: &Path) -> Result<Vec<GeneratedFile>> {
    generate(transform_library(options)?, output_root)
}

pub fn generate_sub_app(options: SubAppOptions, output_root: &Path) -> Result<Vec<GeneratedFile>> {
    generate(transform_sub_app(options)?, output_root)
}

pub fn generate_angular_app(
    options: AngularAppOptions,
    output_root: &Path,
) -> Result<Vec<GeneratedFile>> {
    generate(transform_angular_app(options)?, output_root)
}

pub fn write_application(
    options: ApplicationOptions,
    output_root: &Path,
) -> Result<Vec<GeneratedFile>> {
    let files = generate_application(options, output_root)?;
    write_generated_files(&files)?;
    Ok(files)
}

pub fn write_configuration(
    options: ConfigurationOptions,
    output_root: &Path,
) -> Result<Vec<GeneratedFile>> {
    let files = generate_configuration(options, output_root)?;
    write_generated_files(&files)?;
    Ok(files)
}

pub fn write_library(options: LibraryOptions, output_root: &Path) -> Result<Vec<GeneratedFile>> {
    let files = generate_library(options, output_root)?;
    write_generated_files(&files)?;
    Ok(files)
}

pub fn write_sub_app(options: SubAppOptions, output_root: &Path) -> Result<Vec<GeneratedFile>> {
    let files = generate_sub_app(options, output_root)?;
    write_generated_files(&files)?;
    Ok(files)
}

pub fn write_angular_app(
    options: AngularAppOptions,
    output_root: &Path,
) -> Result<Vec<GeneratedFile>> {
    let files = generate_angular_app(options, output_root)?;
    write_generated_files(&files)?;
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_root(test_name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after unix epoch")
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("nestrs-schematics-generators-{test_name}-{nanos}"));
        std::fs::create_dir_all(&root).expect("temp root should be created");
        root
    }

    fn has_path(files: &[GeneratedFile], suffix: &str) -> bool {
        let suffix = Path::new(suffix);
        files.iter().any(|file| file.path.ends_with(suffix))
    }

    #[test]
    fn generates_configuration_without_collection_schema() {
        let root = temp_root("configuration");
        let files = generate_configuration(
            ConfigurationOptions {
                project: Some(PathBuf::from("config")),
                language: Some("rs".to_string()),
                collection: Some("custom-collection".to_string()),
                source_root: None,
            },
            &root,
        )
        .expect("configuration should generate");

        assert!(has_path(&files, "config/nestrs-cli.json"));
        assert!(files[0].contents.contains("\"language\": \"rs\""));
        assert!(
            files[0]
                .contents
                .contains("\"collection\": \"custom-collection\"")
        );
    }

    #[test]
    fn generators_preserve_nested_template_directories() {
        let root = temp_root("nested");
        let app_files = generate_application(
            ApplicationOptions {
                name: "Cats API".to_string(),
                author: None,
                description: None,
                directory: None,
                strict: None,
                version: None,
                language: None,
                package_manager: None,
                dependencies: None,
                dev_dependencies: None,
                spec: None,
                spec_file_suffix: None,
            },
            &root,
        )
        .expect("application should generate");
        assert!(has_path(&app_files, "cats-api/src/main.rs"));
        assert!(has_path(&app_files, "cats-api/tests/app_e2e_spec.rs"));

        let library_files = generate_library(
            LibraryOptions {
                name: "CatsCore".to_string(),
                prefix: None,
                language: None,
                path: None,
                root_dir: None,
            },
            &root,
        )
        .expect("library should generate");
        assert!(has_path(
            &library_files,
            "libs/cats-core/src/cats_core_module.rs"
        ));

        let sub_app_files = generate_sub_app(
            SubAppOptions {
                name: Some("Worker".to_string()),
                ..SubAppOptions::default()
            },
            &root,
        )
        .expect("sub-app should generate");
        assert!(has_path(&sub_app_files, "apps/worker/src/main.rs"));
        assert!(has_path(
            &sub_app_files,
            "apps/worker/tests/app_e2e_spec.rs"
        ));
    }

    #[test]
    fn generates_angular_app_module_files() {
        let root = temp_root("angular");
        let files = generate_angular_app(
            AngularAppOptions {
                init_app: Some(false),
                name: Some("Web Client".to_string()),
            },
            &root,
        )
        .expect("angular app should generate");

        assert!(has_path(&files, "angular/angular_module.rs"));
        assert!(
            files
                .iter()
                .any(|file| file.contents.contains("pub struct AngularModule"))
        );
    }
}
