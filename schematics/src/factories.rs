//! Option transforms ported from upstream `src/lib/*/*.factory.ts`.

use crate::{
    DEFAULT_LANGUAGE, DEFAULT_PATH_NAME, DEFAULT_SPEC_FILE_SUFFIX, GenerateOptions, Result,
    normalize_to_kebab_or_snake_case,
};
use std::collections::BTreeMap;
use std::env;
use std::path::{Path, PathBuf};

pub const DEFAULT_AUTHOR: &str = "";
pub const DEFAULT_DESCRIPTION: &str = "";
pub const DEFAULT_VERSION: &str = "0.0.1";
pub const DEFAULT_LIB_PATH: &str = "libs";
pub const DEFAULT_APPS_PATH: &str = "apps";
pub const DEFAULT_APP_NAME: &str = "app";
pub const DEFAULT_COLLECTION: &str = "@nestrs/schematics";
pub const DEFAULT_PACKAGE_MANAGER: &str = "npm";
pub const DEFAULT_LIBRARY_PREFIX: &str = "@app";
pub const DEFAULT_ANGULAR_DIRECTORY: &str = "client";
pub const DEFAULT_ANGULAR_MODULE_NAME: &str = "Angular";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FactoryKind {
    Application,
    AngularApp,
    Configuration,
    Library,
    Resource,
    SubApp,
}

impl FactoryKind {
    pub fn from_schematic(name: &str) -> Option<Self> {
        match name {
            "application" => Some(Self::Application),
            "angular-app" => Some(Self::AngularApp),
            "configuration" | "config" => Some(Self::Configuration),
            "library" | "lib" => Some(Self::Library),
            "resource" | "res" => Some(Self::Resource),
            "sub-app" | "app" => Some(Self::SubApp),
            _ => None,
        }
    }

    pub fn schematic_name(self) -> &'static str {
        match self {
            Self::Application => "application",
            Self::AngularApp => "angular-app",
            Self::Configuration => "configuration",
            Self::Library => "library",
            Self::Resource => "resource",
            Self::SubApp => "sub-app",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ApplicationOptions {
    pub name: String,
    pub author: Option<String>,
    pub description: Option<String>,
    pub directory: Option<PathBuf>,
    pub strict: Option<bool>,
    pub version: Option<String>,
    pub language: Option<String>,
    pub package_manager: Option<String>,
    pub dependencies: Option<String>,
    pub dev_dependencies: Option<String>,
    pub spec: Option<bool>,
    pub spec_file_suffix: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ConfigurationOptions {
    pub project: Option<PathBuf>,
    pub language: Option<String>,
    pub collection: Option<String>,
    pub source_root: Option<String>,
}

#[derive(Debug, Clone)]
pub struct LibraryOptions {
    pub name: String,
    pub prefix: Option<String>,
    pub language: Option<String>,
    pub path: Option<PathBuf>,
    pub root_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, Default)]
pub struct SubAppOptions {
    pub name: Option<String>,
    pub language: Option<String>,
    pub path: Option<PathBuf>,
    pub root_dir: Option<PathBuf>,
    pub source_root: Option<String>,
    pub spec_file_suffix: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceTransport {
    Rest,
    GraphqlCodeFirst,
    GraphqlSchemaFirst,
    Microservice,
    Ws,
}

impl ResourceTransport {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Rest => "rest",
            Self::GraphqlCodeFirst => "graphql-code-first",
            Self::GraphqlSchemaFirst => "graphql-schema-first",
            Self::Microservice => "microservice",
            Self::Ws => "ws",
        }
    }
}

impl TryFrom<&str> for ResourceTransport {
    type Error = Box<dyn std::error::Error + Send + Sync>;

    fn try_from(value: &str) -> Result<Self> {
        match value {
            "rest" => Ok(Self::Rest),
            "graphql-code-first" => Ok(Self::GraphqlCodeFirst),
            "graphql-schema-first" => Ok(Self::GraphqlSchemaFirst),
            "microservice" => Ok(Self::Microservice),
            "ws" => Ok(Self::Ws),
            _ => Err(format!("unsupported resource type '{value}'").into()),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ResourceOptions {
    pub name: String,
    pub path: Option<PathBuf>,
    pub source_root: Option<String>,
    pub language: Option<String>,
    pub flat: Option<bool>,
    pub spec: Option<bool>,
    pub spec_file_suffix: Option<String>,
    pub resource_type: Option<ResourceTransport>,
    pub skip_import: Option<bool>,
    pub crud: Option<bool>,
    pub is_swagger_installed: Option<bool>,
}

#[derive(Debug, Clone, Default)]
pub struct AngularAppOptions {
    pub init_app: Option<bool>,
    pub name: Option<String>,
}

pub fn transform_application(options: ApplicationOptions) -> Result<GenerateOptions> {
    let raw_name = normalize_to_kebab_or_snake_case(&options.name);
    let target_path = options
        .directory
        .filter(|path| path != Path::new("undefined"))
        .unwrap_or_else(|| PathBuf::from(&raw_name));
    let package_name = resolve_package_name(&options.name);
    let language = value_or(options.language, DEFAULT_LANGUAGE);
    let spec_file_suffix = spec_suffix(options.spec_file_suffix);
    let package_manager = match options.package_manager.as_deref() {
        None | Some("undefined") => DEFAULT_PACKAGE_MANAGER.to_string(),
        Some(value) => value.to_string(),
    };
    let mut extra = BTreeMap::new();
    extra.insert("name".to_string(), package_name.clone());
    extra.insert(
        "author".to_string(),
        value_or(options.author, DEFAULT_AUTHOR),
    );
    extra.insert(
        "description".to_string(),
        value_or(options.description, DEFAULT_DESCRIPTION),
    );
    extra.insert(
        "version".to_string(),
        value_or(options.version, DEFAULT_VERSION),
    );
    extra.insert("packageManager".to_string(), package_manager);
    extra.insert(
        "strict".to_string(),
        bool_string(options.strict.unwrap_or(false)),
    );
    extra.insert(
        "dependencies".to_string(),
        options.dependencies.unwrap_or_default(),
    );
    extra.insert(
        "devDependencies".to_string(),
        options.dev_dependencies.unwrap_or_default(),
    );

    Ok(GenerateOptions {
        schematic: FactoryKind::Application.schematic_name().to_string(),
        name: package_name,
        path: Some(target_path),
        language,
        spec: options.spec.unwrap_or(true),
        flat: true,
        spec_file_suffix,
        extra,
    })
}

pub fn transform_configuration(options: ConfigurationOptions) -> Result<GenerateOptions> {
    let collection = value_or(options.collection, DEFAULT_COLLECTION);
    let source_root = value_or(options.source_root, DEFAULT_PATH_NAME);
    let mut extra = BTreeMap::new();
    extra.insert("collection".to_string(), collection);
    extra.insert("sourceRoot".to_string(), source_root);

    Ok(GenerateOptions {
        schematic: FactoryKind::Configuration.schematic_name().to_string(),
        name: "configuration".to_string(),
        path: options.project,
        language: value_or(options.language, DEFAULT_LANGUAGE),
        spec: true,
        flat: true,
        spec_file_suffix: DEFAULT_SPEC_FILE_SUFFIX.to_string(),
        extra,
    })
}

pub fn transform_library(options: LibraryOptions) -> Result<GenerateOptions> {
    if options.name.trim().is_empty() {
        return Err("Option (name) is required.".into());
    }
    let root_dir = options
        .root_dir
        .unwrap_or_else(|| PathBuf::from(DEFAULT_LIB_PATH));
    let mut path = root_dir.clone();
    if let Some(option_path) = options.path {
        path.push(option_path);
    }
    let name = normalize_to_kebab_or_snake_case(&options.name);
    let prefix = value_or(options.prefix, DEFAULT_LIBRARY_PREFIX);
    let mut extra = BTreeMap::new();
    insert_project_defaults(&mut extra, DEFAULT_SPEC_FILE_SUFFIX);
    extra.insert("prefix".to_string(), prefix.clone());
    extra.insert("rootDir".to_string(), path_to_string(&root_dir));
    extra.insert("packageKey".to_string(), package_key(&prefix, &name));

    Ok(GenerateOptions {
        schematic: FactoryKind::Library.schematic_name().to_string(),
        name,
        path: Some(path),
        language: value_or(options.language, DEFAULT_LANGUAGE),
        spec: true,
        flat: false,
        spec_file_suffix: DEFAULT_SPEC_FILE_SUFFIX.to_string(),
        extra,
    })
}

pub fn transform_sub_app(options: SubAppOptions) -> Result<GenerateOptions> {
    let root_dir = options
        .root_dir
        .unwrap_or_else(|| PathBuf::from(DEFAULT_APPS_PATH));
    let mut path = root_dir.clone();
    if let Some(option_path) = options.path {
        path.push(option_path);
    }
    let name = normalize_to_kebab_or_snake_case(
        &options
            .name
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_APP_NAME.to_string()),
    );
    let spec_file_suffix = spec_suffix(options.spec_file_suffix);
    let mut extra = BTreeMap::new();
    insert_project_defaults(&mut extra, &spec_file_suffix);
    extra.insert("rootDir".to_string(), path_to_string(&root_dir));
    extra.insert(
        "sourceRoot".to_string(),
        value_or(options.source_root, DEFAULT_PATH_NAME),
    );
    extra.insert("specFileSuffix".to_string(), spec_file_suffix.clone());

    Ok(GenerateOptions {
        schematic: FactoryKind::SubApp.schematic_name().to_string(),
        name,
        path: Some(path),
        language: value_or(options.language, DEFAULT_LANGUAGE),
        spec: true,
        flat: false,
        spec_file_suffix,
        extra,
    })
}

pub fn transform_resource(options: ResourceOptions) -> Result<GenerateOptions> {
    if options.name.trim().is_empty() {
        return Err("Option (name) is required.".into());
    }
    let language = value_or(options.language, DEFAULT_LANGUAGE);
    if language != "rs" {
        return Err("The \"resource\" schematic only supports Rust language (`rs`).".into());
    }
    let resource_type = options.resource_type.unwrap_or(ResourceTransport::Rest);
    let crud = options.crud.unwrap_or(true);
    let skip_import = options.skip_import.unwrap_or(false);
    let is_swagger_installed = options.is_swagger_installed.unwrap_or(false);
    let mut extra = BTreeMap::new();
    extra.insert("metadata".to_string(), "imports".to_string());
    extra.insert("type".to_string(), resource_type.as_str().to_string());
    extra.insert("crud".to_string(), bool_string(crud));
    extra.insert("skipImport".to_string(), bool_string(skip_import));
    extra.insert(
        "isSwaggerInstalled".to_string(),
        bool_string(is_swagger_installed),
    );
    if let Some(source_root) = options.source_root {
        extra.insert("sourceRoot".to_string(), source_root);
    }

    Ok(GenerateOptions {
        schematic: FactoryKind::Resource.schematic_name().to_string(),
        name: options.name,
        path: options.path,
        language,
        spec: options.spec.unwrap_or(true),
        flat: options.flat.unwrap_or(false),
        spec_file_suffix: spec_suffix(options.spec_file_suffix),
        extra,
    })
}

pub fn transform_angular_app(options: AngularAppOptions) -> Result<GenerateOptions> {
    let directory = options
        .name
        .map(|name| normalize_to_kebab_or_snake_case(&name))
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| DEFAULT_ANGULAR_DIRECTORY.to_string());
    let mut extra = BTreeMap::new();
    extra.insert("directory".to_string(), directory);
    extra.insert("metadata".to_string(), "imports".to_string());
    extra.insert("type".to_string(), "module".to_string());
    extra.insert(
        "initApp".to_string(),
        bool_string(options.init_app.unwrap_or(false)),
    );

    Ok(GenerateOptions {
        schematic: FactoryKind::AngularApp.schematic_name().to_string(),
        name: DEFAULT_ANGULAR_MODULE_NAME.to_string(),
        path: None,
        language: DEFAULT_LANGUAGE.to_string(),
        spec: true,
        flat: false,
        spec_file_suffix: DEFAULT_SPEC_FILE_SUFFIX.to_string(),
        extra,
    })
}

fn value_or(value: Option<String>, default: &str) -> String {
    value
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| default.to_string())
}

fn spec_suffix(value: Option<String>) -> String {
    normalize_to_kebab_or_snake_case(
        &value
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| DEFAULT_SPEC_FILE_SUFFIX.to_string()),
    )
}

fn bool_string(value: bool) -> String {
    value.to_string()
}

fn insert_project_defaults(extra: &mut BTreeMap<String, String>, spec_file_suffix: &str) {
    extra.insert("author".to_string(), DEFAULT_AUTHOR.to_string());
    extra.insert("description".to_string(), DEFAULT_DESCRIPTION.to_string());
    extra.insert("version".to_string(), DEFAULT_VERSION.to_string());
    extra.insert(
        "packageManager".to_string(),
        DEFAULT_PACKAGE_MANAGER.to_string(),
    );
    extra.insert("strict".to_string(), bool_string(false));
    extra.insert("specFileSuffix".to_string(), spec_file_suffix.to_string());
}

fn package_key(prefix: &str, name: &str) -> String {
    if prefix.is_empty() {
        name.to_string()
    } else {
        format!("{prefix}/{name}")
    }
}

fn path_to_string(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn resolve_package_name(path: &str) -> String {
    if path == "." {
        return env::current_dir()
            .ok()
            .and_then(|path| {
                path.file_name()
                    .map(|value| value.to_string_lossy().to_string())
            })
            .unwrap_or_else(|| ".".to_string());
    }
    let path = Path::new(path);
    let base = path
        .file_name()
        .map(|value| value.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string_lossy().to_string());
    if let Some(parent) = path.parent() {
        let parent = parent.to_string_lossy().replace('\\', "/");
        if parent.starts_with('@') {
            return format!("{parent}/{base}");
        }
    }
    base
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn application_defaults_match_upstream_transform() {
        let options = transform_application(ApplicationOptions {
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
        })
        .unwrap();

        assert_eq!(options.schematic, "application");
        assert_eq!(options.path, Some(PathBuf::from("cats-api")));
        assert_eq!(options.language, "rs");
        assert!(options.flat);
        assert!(options.spec);
        assert_eq!(options.spec_file_suffix, "spec");
        assert_eq!(options.extra["version"], "0.0.1");
        assert_eq!(options.extra["packageManager"], "npm");
        assert_eq!(options.extra["strict"], "false");
    }

    #[test]
    fn library_defaults_to_libs_and_prefix() {
        let options = transform_library(LibraryOptions {
            name: "CatsCore".to_string(),
            prefix: None,
            language: None,
            path: None,
            root_dir: None,
        })
        .unwrap();

        assert_eq!(options.path, Some(PathBuf::from("libs")));
        assert_eq!(options.name, "cats-core");
        assert_eq!(options.extra["prefix"], "@app");
        assert_eq!(options.extra["packageKey"], "@app/cats-core");
        assert_eq!(options.extra["version"], "0.0.1");
        assert_eq!(options.extra["packageManager"], "npm");
    }

    #[test]
    fn resource_defaults_and_rejects_non_rust() {
        let options = transform_resource(ResourceOptions {
            name: "users".to_string(),
            path: Some(PathBuf::from("features")),
            source_root: None,
            language: None,
            flat: None,
            spec: None,
            spec_file_suffix: Some("testSpec".to_string()),
            resource_type: Some(ResourceTransport::GraphqlSchemaFirst),
            skip_import: None,
            crud: Some(false),
            is_swagger_installed: None,
        })
        .unwrap();

        assert_eq!(options.schematic, "resource");
        assert_eq!(options.spec_file_suffix, "test-spec");
        assert_eq!(options.extra["type"], "graphql-schema-first");
        assert_eq!(options.extra["crud"], "false");
        assert_eq!(options.extra["metadata"], "imports");

        let error = transform_resource(ResourceOptions {
            name: "users".to_string(),
            path: None,
            source_root: None,
            language: Some("ts".to_string()),
            flat: None,
            spec: None,
            spec_file_suffix: None,
            resource_type: None,
            skip_import: None,
            crud: None,
            is_swagger_installed: None,
        })
        .unwrap_err()
        .to_string();
        assert!(error.contains("only supports Rust"));
    }

    #[test]
    fn sub_app_and_angular_paths_follow_upstream_transforms() {
        let sub_app = transform_sub_app(SubAppOptions::default()).unwrap();
        assert_eq!(sub_app.schematic, "sub-app");
        assert_eq!(sub_app.name, "app");
        assert_eq!(sub_app.path, Some(PathBuf::from("apps")));
        assert_eq!(sub_app.extra["specFileSuffix"], "spec");
        assert_eq!(sub_app.extra["strict"], "false");

        let angular = transform_angular_app(AngularAppOptions {
            init_app: Some(true),
            name: Some("Web Client".to_string()),
        })
        .unwrap();
        assert_eq!(angular.schematic, "angular-app");
        assert_eq!(angular.name, "Angular");
        assert_eq!(angular.extra["directory"], "web-client");
        assert_eq!(angular.extra["type"], "module");
    }
}
