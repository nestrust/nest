use crate::module_declarator::DeclarationOptions;
use crate::{GeneratedFile, Result};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatOptions {
    pub cwd: PathBuf,
    pub write: bool,
    pub parser: Option<FormatParser>,
}

impl FormatOptions {
    pub fn new(cwd: impl Into<PathBuf>) -> Self {
        Self {
            cwd: cwd.into(),
            write: false,
            parser: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatParser {
    Rust,
    Json,
    Markdown,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormattedFile {
    pub path: PathBuf,
    pub contents: String,
    pub changed: bool,
}

pub trait PrettierFormatter {
    fn format_text(&self, path: &Path, contents: &str, options: &FormatOptions) -> Result<String>;

    fn format_files(
        &self,
        files: &[GeneratedFile],
        options: &FormatOptions,
    ) -> Result<Vec<FormattedFile>> {
        files
            .iter()
            .map(|file| {
                let formatted = self.format_text(&file.path, &file.contents, options)?;
                Ok(FormattedFile {
                    path: file.path.clone(),
                    changed: formatted != file.contents,
                    contents: formatted,
                })
            })
            .collect()
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct NoopPrettierFormatter;

impl PrettierFormatter for NoopPrettierFormatter {
    fn format_text(
        &self,
        _path: &Path,
        contents: &str,
        _options: &FormatOptions,
    ) -> Result<String> {
        Ok(contents.to_string())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RustModuleEdit {
    pub module_path: PathBuf,
    pub declaration: DeclarationOptions,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RustEditResult {
    pub path: PathBuf,
    pub contents: String,
    pub changed: bool,
}

pub trait RustModuleEditor {
    fn add_module_declaration(&self, source: &str, edit: &RustModuleEdit)
    -> Result<RustEditResult>;
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TextRustModuleEditor;

impl RustModuleEditor for TextRustModuleEditor {
    fn add_module_declaration(
        &self,
        source: &str,
        edit: &RustModuleEdit,
    ) -> Result<RustEditResult> {
        let module_name = match &edit.declaration.element_type {
            Some(element_type) => format!(
                "{}_{}",
                edit.declaration.name.replace('-', "_"),
                element_type
            ),
            None => edit.declaration.name.replace('-', "_"),
        };
        let line = format!("pub mod {module_name};");
        let contents = if source.lines().any(|existing| existing.trim() == line) {
            source.to_string()
        } else if source.ends_with('\n') {
            format!("{source}{line}\n")
        } else {
            format!("{source}\n{line}\n")
        };
        Ok(RustEditResult {
            path: edit.module_path.clone(),
            changed: contents != source,
            contents,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noop_formatter_reports_unchanged_files() {
        let formatter = NoopPrettierFormatter;
        let files = vec![GeneratedFile {
            path: PathBuf::from("src/app_service.rs"),
            contents: "pub struct AppService;\n".to_string(),
        }];

        let formatted = formatter
            .format_files(&files, &FormatOptions::new("."))
            .expect("formatting should succeed");

        assert_eq!(formatted.len(), 1);
        assert!(!formatted[0].changed);
        assert_eq!(formatted[0].contents, files[0].contents);
    }

    #[test]
    fn text_rust_editor_delegates_to_module_declarator() {
        let editor = TextRustModuleEditor;
        let source = "pub mod existing;\n";
        let edit = RustModuleEdit {
            module_path: PathBuf::from("src/app_module.rs"),
            declaration: DeclarationOptions {
                metadata: "providers".to_string(),
                element_type: Some("service".to_string()),
                name: "cats".to_string(),
                class_name: None,
                path: PathBuf::from("src/cats"),
                module: PathBuf::from("src/app_module.rs"),
                symbol: None,
                static_options: None,
            },
        };

        let result = editor
            .add_module_declaration(source, &edit)
            .expect("module edit should succeed");

        assert!(result.changed);
        assert_eq!(result.path, PathBuf::from("src/app_module.rs"));
        assert!(result.contents.contains("pub mod cats_service;"));
    }
}
