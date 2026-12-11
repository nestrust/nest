use crate::GeneratedFile;
use crate::tree::{Result, Tree};
use std::ffi::OsStr;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

pub trait FormatTarget {
    fn format_target(&mut self) -> Result<()>;
}

impl FormatTarget for Tree {
    fn format_target(&mut self) -> Result<()> {
        format_tree(self)
    }
}

impl FormatTarget for [GeneratedFile] {
    fn format_target(&mut self) -> Result<()> {
        format_generated_files(self)
    }
}

impl FormatTarget for Vec<GeneratedFile> {
    fn format_target(&mut self) -> Result<()> {
        format_generated_files(self)
    }
}

pub fn format_files<T>(target: &mut T) -> Result<()>
where
    T: FormatTarget + ?Sized,
{
    target.format_target()
}

pub fn format_tree(tree: &mut Tree) -> Result<()> {
    for path in tree.list_files() {
        if !is_formattable_path(Path::new(&path)) {
            continue;
        }
        let Some(contents) = tree.read_to_string(&path)? else {
            continue;
        };
        let formatted = format_text(&path, &contents);
        if formatted != contents {
            tree.write(path, formatted)?;
        }
    }
    Ok(())
}

pub fn format_generated_files(files: &mut [GeneratedFile]) -> Result<()> {
    for file in files {
        if is_formattable_path(&file.path) {
            file.contents = format_text(&file.path, &file.contents);
        }
    }
    Ok(())
}

pub fn format_files_with_prettier(files: &mut [GeneratedFile]) -> Result<()> {
    if prettier_command().is_none() {
        return format_generated_files(files);
    }

    for file in files {
        if !is_formattable_path(&file.path) {
            continue;
        }
        file.contents = format_with_prettier(&file.path, &file.contents)
            .unwrap_or_else(|_| format_text(&file.path, &file.contents));
    }
    Ok(())
}

pub fn format_tree_with_prettier(tree: &mut Tree) -> Result<()> {
    if prettier_command().is_none() {
        return format_tree(tree);
    }

    for path in tree.list_files() {
        if !is_formattable_path(Path::new(&path)) {
            continue;
        }
        let Some(contents) = tree.read_to_string(&path)? else {
            continue;
        };
        let formatted = format_with_prettier(Path::new(&path), &contents)
            .unwrap_or_else(|_| format_text(&path, &contents));
        if formatted != contents {
            tree.write(path, formatted)?;
        }
    }
    Ok(())
}

pub fn format_text(path: impl AsRef<Path>, contents: &str) -> String {
    let normalized = contents.replace("\r\n", "\n").replace('\r', "\n");
    let mut output = String::new();
    for line in normalized.split('\n') {
        output.push_str(line.trim_end_matches([' ', '\t']));
        output.push('\n');
    }

    if !normalized.ends_with('\n') && output.ends_with('\n') {
        let _ = output.pop();
    }

    if is_formattable_path(path.as_ref()) {
        ensure_single_final_newline(output)
    } else {
        output
    }
}

fn format_with_prettier(path: impl AsRef<Path>, contents: &str) -> Result<String> {
    let Some(command_name) = prettier_command() else {
        return Ok(format_text(path, contents));
    };
    let parser = prettier_parser(path.as_ref());
    let mut command = Command::new(command_name);
    command
        .arg("--stdin-filepath")
        .arg(path.as_ref())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(parser) = parser {
        command.arg("--parser").arg(parser);
    }

    let mut child = command
        .spawn()
        .map_err(|error| format!("failed to spawn prettier: {error}"))?;
    if let Some(stdin) = child.stdin.as_mut() {
        stdin
            .write_all(contents.as_bytes())
            .map_err(|error| format!("failed to write prettier stdin: {error}"))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|error| format!("failed to read prettier output: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "prettier failed for {}: {}",
            path.as_ref().display(),
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(String::from_utf8(output.stdout)?)
}

fn prettier_command() -> Option<String> {
    std::env::var("NESTRS_PRETTIER")
        .ok()
        .filter(|value| !value.trim().is_empty())
}

fn prettier_parser(path: &Path) -> Option<&'static str> {
    match path.extension().and_then(OsStr::to_str) {
        Some("ts") => Some("typescript"),
        Some("js") | Some("mjs") | Some("cjs") => Some("babel"),
        Some("json") => Some("json"),
        Some("md") | Some("markdown") => Some("markdown"),
        _ => None,
    }
}

fn is_formattable_path(path: &Path) -> bool {
    matches!(
        path.extension().and_then(OsStr::to_str),
        Some("ts" | "js" | "mjs" | "cjs" | "json" | "md" | "markdown")
    )
}

fn ensure_single_final_newline(mut output: String) -> String {
    while output.ends_with("\n\n") {
        output.pop();
    }
    if !output.ends_with('\n') {
        output.push('\n');
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn normalizes_newlines_and_trailing_whitespace_for_files() {
        let mut files = vec![GeneratedFile {
            path: PathBuf::from("src/main.ts"),
            contents: "const a = 1;  \r\nconst b = 2;\t".to_string(),
        }];

        format_files(&mut files).unwrap();

        assert_eq!(files[0].contents, "const a = 1;\nconst b = 2;\n");
    }

    #[test]
    fn formats_tree_files_by_supported_extension() {
        let mut tree = Tree::new();
        tree.write("README.md", "hello  \r\n").unwrap();
        tree.write("image.svg", "<svg>  ").unwrap();

        format_tree(&mut tree).unwrap();

        assert_eq!(
            tree.read_to_string("README.md").unwrap().unwrap(),
            "hello\n"
        );
        assert_eq!(
            tree.read_to_string("image.svg").unwrap().unwrap(),
            "<svg>  "
        );
    }
}
