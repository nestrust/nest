pub mod formatting;
pub mod jsonc;
pub mod pluralize;
pub mod rules;
pub mod tree;

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::{Component, Path, PathBuf};

pub mod adapters;
pub mod factories;
pub mod generators;
pub mod module_declarator;
pub mod nest_add;
pub mod object_sorting;
pub mod resource;
pub mod template;

pub type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

pub const DEFAULT_LANGUAGE: &str = "rs";
pub const DEFAULT_PATH_NAME: &str = "src";
pub const DEFAULT_SPEC_FILE_SUFFIX: &str = "spec";

#[derive(Debug)]
pub struct Collection {
    pub schematics: BTreeMap<String, Schematic>,
}

#[derive(Debug)]
pub struct Schematic {
    pub factory: String,
    pub description: String,
    pub schema: Option<String>,
    pub aliases: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Location {
    pub name: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone)]
pub struct GenerateOptions {
    pub schematic: String,
    pub name: String,
    pub path: Option<PathBuf>,
    pub language: String,
    pub spec: bool,
    pub flat: bool,
    pub spec_file_suffix: String,
    pub extra: BTreeMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct TransformedOptions {
    pub schematic: String,
    pub name: String,
    pub class_name: String,
    pub path: PathBuf,
    pub language: String,
    pub spec: bool,
    pub spec_file_suffix: String,
    pub extra: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedFile {
    pub path: PathBuf,
    pub contents: String,
}

pub fn load_collection() -> Result<Collection> {
    parse_collection(include_str!("../assets/collection.json"))
}

pub fn parse_name(name: &str, path: Option<&Path>) -> Location {
    let name_path = Path::new(name);
    let name_without_path = name_path
        .file_name()
        .map(|value| value.to_string_lossy().to_string())
        .unwrap_or_else(|| name.to_string());
    let mut normalized_path = PathBuf::from("/");
    if let Some(path) = path {
        normalized_path.push(path);
    }
    if let Some(parent) = name_path.parent() {
        normalized_path.push(parent);
    }
    Location {
        name: name_without_path,
        path: normalize_path(&normalized_path),
    }
}

pub fn relative_path(from: &Path, to: &Path) -> String {
    let from_dir = from.parent().unwrap_or_else(|| Path::new(""));
    let to_dir = to.parent().unwrap_or_else(|| Path::new(""));
    let prefix = pathdiff(from_dir, to_dir);
    let basename = to
        .file_name()
        .map(|value| value.to_string_lossy().to_string())
        .unwrap_or_default();
    if prefix.is_empty() || prefix == "." {
        format!("./{basename}")
    } else if prefix.starts_with('.') {
        format!("{prefix}/{basename}")
    } else {
        format!("./{prefix}/{basename}")
    }
}

pub fn transform_options(options: GenerateOptions) -> TransformedOptions {
    let location = parse_name(&options.name, options.path.as_deref());
    let name = normalize_to_kebab_or_snake_case(&location.name);
    let mut path = normalize_to_path_case(&location.path);
    if !options.flat {
        path.push(&name);
    }

    TransformedOptions {
        schematic: options.schematic,
        class_name: name.clone(),
        name,
        path,
        language: options.language,
        spec: options.spec,
        spec_file_suffix: normalize_to_kebab_or_snake_case(&options.spec_file_suffix),
        extra: options.extra,
    }
}

pub fn generate(options: GenerateOptions, output_root: &Path) -> Result<Vec<GeneratedFile>> {
    let collection = load_collection()?;
    let schematic = resolve_schematic(&collection, &options.schematic)
        .ok_or_else(|| format!("unknown schematic '{}'", options.schematic))?;
    let transformed = transform_options(options);
    let template_root = template_root_for(schematic, &transformed)?;
    let mut files = Vec::new();
    render_dir(
        &template_root,
        &template_root,
        output_root,
        &transformed,
        &mut files,
    )?;
    Ok(files)
}

pub fn write_generated_files(files: &[GeneratedFile]) -> Result<()> {
    for file in files {
        if let Some(parent) = file.path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("failed to create {}: {error}", parent.display()))?;
        }
        fs::write(&file.path, &file.contents)
            .map_err(|error| format!("failed to write {}: {error}", file.path.display()))?;
    }
    Ok(())
}

pub fn resolve_schematic<'a>(collection: &'a Collection, name: &str) -> Option<&'a Schematic> {
    collection.schematics.get(name).or_else(|| {
        collection
            .schematics
            .values()
            .find(|schematic| schematic.aliases.iter().any(|alias| alias == name))
    })
}

pub fn normalize_to_kebab_or_snake_case(input: &str) -> String {
    let separator = if input.contains('_') { '_' } else { '-' };
    split_words(input).join(&separator.to_string())
}

pub fn classify(input: &str) -> String {
    split_words(input)
        .into_iter()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

pub fn camelize(input: &str) -> String {
    let classified = classify(input);
    let mut chars = classified.chars();
    match chars.next() {
        Some(first) => first.to_lowercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

pub fn singular(input: &str) -> String {
    pluralize::singular(input)
}

pub fn parse_collection(source: &str) -> Result<Collection> {
    let schematics_body = object_body_after(source, "\"schematics\"")
        .ok_or_else(|| "collection is missing schematics object".to_string())?;
    let mut schematics = BTreeMap::new();
    let mut offset = 0;
    while let Some((name, body, next_offset)) = next_named_object(schematics_body, offset) {
        let factory = string_value(body, "\"factory\"").unwrap_or_default();
        if factory.is_empty() {
            offset = next_offset;
            continue;
        }
        schematics.insert(
            name,
            Schematic {
                factory,
                description: string_value(body, "\"description\"").unwrap_or_default(),
                schema: string_value(body, "\"schema\""),
                aliases: string_array_value(body, "\"aliases\""),
            },
        );
        offset = next_offset;
    }
    Ok(Collection { schematics })
}

fn template_root_for(schematic: &Schematic, options: &TransformedOptions) -> Result<PathBuf> {
    let factory_path = schematic
        .factory
        .split('#')
        .next()
        .ok_or_else(|| "invalid schematic factory".to_string())?
        .trim_start_matches("./")
        .replace('/', "\\");
    let schematic_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join(factory_path)
        .parent()
        .ok_or_else(|| "invalid schematic factory path".to_string())?
        .to_path_buf();

    let language_root = schematic_dir.join("files").join(&options.language);
    if language_root.exists() {
        return Ok(language_root);
    }
    let files_root = schematic_dir.join("files");
    if files_root.exists() {
        return Ok(files_root);
    }
    let workspace_root = schematic_dir.join("workspace").join(&options.language);
    if workspace_root.exists() {
        return Ok(workspace_root);
    }
    Err(format!(
        "schematic '{}' does not have a supported template folder yet",
        options.schematic
    )
    .into())
}

fn render_dir(
    root: &Path,
    template_root: &Path,
    output_root: &Path,
    options: &TransformedOptions,
    files: &mut Vec<GeneratedFile>,
) -> Result<()> {
    for entry in fs::read_dir(template_root)
        .map_err(|error| format!("failed to read {}: {error}", template_root.display()))?
    {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            render_dir(root, &path, output_root, options, files)?;
            continue;
        }
        let relative = path.strip_prefix(root)?;
        if !options.spec && relative.to_string_lossy().contains("__specFileSuffix__") {
            continue;
        }
        let target_relative = render_path(relative, options);
        let target_path = output_root.join(&options.path).join(target_relative);
        let contents = fs::read_to_string(&path)
            .map_err(|error| format!("failed to read template {}: {error}", path.display()))?;
        files.push(GeneratedFile {
            path: target_path,
            contents: render_template(&contents, options),
        });
    }
    Ok(())
}

fn render_path(path: &Path, options: &TransformedOptions) -> PathBuf {
    let rendered = path
        .components()
        .map(|component| {
            let rendered = render_template(&component.as_os_str().to_string_lossy(), options);
            normalize_rust_template_filename(&rendered)
        })
        .collect::<Vec<_>>();
    rendered.iter().collect()
}

fn normalize_rust_template_filename(name: &str) -> String {
    if let Some(stem) = name.strip_suffix(".rs") {
        format!("{}.rs", stem.replace(['-', '.'], "_"))
    } else {
        name.to_string()
    }
}

fn render_template(template: &str, options: &TransformedOptions) -> String {
    template::render_template(template, options)
}

fn normalize_path(path: &Path) -> PathBuf {
    let mut output = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Prefix(_) | Component::RootDir | Component::CurDir => {}
            Component::ParentDir => {
                output.pop();
            }
            Component::Normal(value) => output.push(value),
        }
    }
    output
}

fn normalize_to_path_case(path: &Path) -> PathBuf {
    path.components()
        .filter_map(|component| match component {
            Component::Normal(value) => {
                Some(normalize_to_kebab_or_snake_case(&value.to_string_lossy()))
            }
            _ => None,
        })
        .collect()
}

fn split_words(input: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut previous: Option<char> = None;
    for char in input.chars() {
        if char == '-' || char == '_' || char == ' ' || char == '/' || char == '\\' {
            if !current.is_empty() {
                words.push(current.to_lowercase());
                current.clear();
            }
            previous = Some(char);
            continue;
        }
        if char.is_uppercase()
            && !current.is_empty()
            && previous.is_some_and(|previous| previous.is_lowercase() || previous.is_ascii_digit())
        {
            words.push(current.to_lowercase());
            current.clear();
        }
        current.push(char);
        previous = Some(char);
    }
    if !current.is_empty() {
        words.push(current.to_lowercase());
    }
    words
}

fn pathdiff(from: &Path, to: &Path) -> String {
    let from_parts: Vec<_> = from.components().collect();
    let to_parts: Vec<_> = to.components().collect();
    let common = from_parts
        .iter()
        .zip(to_parts.iter())
        .take_while(|(left, right)| left == right)
        .count();
    let mut parts = vec!["..".to_string(); from_parts.len().saturating_sub(common)];
    parts.extend(
        to_parts[common..]
            .iter()
            .map(|component| component.as_os_str().to_string_lossy().to_string()),
    );
    if parts.is_empty() {
        ".".to_string()
    } else {
        parts.join("/")
    }
}

fn object_body_after<'a>(source: &'a str, key: &str) -> Option<&'a str> {
    let key_index = source.find(key)?;
    let open_index = source[key_index..].find('{')? + key_index;
    matching_body(source, open_index)
}

fn next_named_object(source: &str, offset: usize) -> Option<(String, &str, usize)> {
    let rest = &source[offset..];
    let name_start = rest.find('"')? + offset;
    let name_end = source[name_start + 1..].find('"')? + name_start + 1;
    let name = source[name_start + 1..name_end].to_string();
    let open_index = source[name_end..].find('{')? + name_end;
    let body = matching_body(source, open_index)?;
    let next_offset = open_index + body.len() + 2;
    Some((name, body, next_offset))
}

fn matching_body(source: &str, open_index: usize) -> Option<&str> {
    let bytes = source.as_bytes();
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    for index in open_index..source.len() {
        let byte = bytes[index];
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
            continue;
        }
        match byte {
            b'"' => in_string = true,
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&source[open_index + 1..index]);
                }
            }
            _ => {}
        }
    }
    None
}

fn string_value(source: &str, key: &str) -> Option<String> {
    let key_index = source.find(key)?;
    let colon_index = source[key_index..].find(':')? + key_index;
    let value_start = source[colon_index..].find('"')? + colon_index + 1;
    let value_end = source[value_start..].find('"')? + value_start;
    Some(source[value_start..value_end].to_string())
}

fn string_array_value(source: &str, key: &str) -> Vec<String> {
    let Some(key_index) = source.find(key) else {
        return Vec::new();
    };
    let Some(open_index) = source[key_index..].find('[').map(|value| value + key_index) else {
        return Vec::new();
    };
    let Some(close_index) = source[open_index..]
        .find(']')
        .map(|value| value + open_index)
    else {
        return Vec::new();
    };
    source[open_index + 1..close_index]
        .split(',')
        .filter_map(|value| {
            let value = value.trim().trim_matches('"');
            (!value.is_empty()).then(|| value.to_string())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_name_and_path_like_upstream() {
        let location = parse_name("users/admin", Some(Path::new("features")));
        assert_eq!(location.name, "admin");
        assert_eq!(location.path, PathBuf::from("features/users"));
    }

    #[test]
    fn normalizes_to_kebab_or_snake_case() {
        assert_eq!(
            normalize_to_kebab_or_snake_case("CatsService"),
            "cats-service"
        );
        assert_eq!(
            normalize_to_kebab_or_snake_case("cats_service"),
            "cats_service"
        );
    }

    #[test]
    fn loads_all_upstream_schematics() {
        let collection = load_collection().unwrap();
        assert_eq!(collection.schematics.len(), 20);
        assert!(resolve_schematic(&collection, "co").is_some());
    }
}
