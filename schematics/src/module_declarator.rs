use crate::{classify, relative_path};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclarationOptions {
    pub metadata: String,
    pub element_type: Option<String>,
    pub name: String,
    pub class_name: Option<String>,
    pub path: PathBuf,
    pub module: PathBuf,
    pub symbol: Option<String>,
    pub static_options: Option<StaticOptions>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaticOptions {
    pub name: String,
    pub value: String,
}

pub fn find_module_file(root: &Path, generated_path: &Path) -> Option<PathBuf> {
    let mut current = root.join(generated_path);
    loop {
        if let Some(module) = find_module_in_dir(&current) {
            return module.strip_prefix(root).ok().map(PathBuf::from);
        }
        if !current.pop() || current == root.parent().unwrap_or(root) {
            return None;
        }
    }
}

pub fn declare_module(content: &str, options: &DeclarationOptions) -> String {
    let symbol = compute_symbol(options);
    let with_import = declare_import(content, options, &symbol);
    declare_metadata(&with_import, &options.metadata, &symbol)
}

pub fn declare_import(content: &str, options: &DeclarationOptions, symbol: &str) -> String {
    if content.contains(&format!("import {{ {symbol} }}")) {
        return content.to_string();
    }
    let import_path = compute_import_path(options);
    let import_line = format!("import {{ {symbol} }} from '{import_path}';");
    let mut lines = content.lines().map(ToString::to_string).collect::<Vec<_>>();
    let insert_at = lines
        .iter()
        .rposition(|line| line.contains("} from '") || line.contains("} from \""))
        .map(|index| index + 1)
        .unwrap_or(0);
    lines.insert(insert_at, import_line);
    join_preserving_final_newline(lines, content.ends_with('\n'))
}

pub fn declare_metadata(content: &str, metadata: &str, symbol: &str) -> String {
    let Some(object_start) = find_module_object_start(content) else {
        return content.to_string();
    };
    let Some(object_end) = find_matching_brace(content, object_start) else {
        return content.to_string();
    };
    let object_body = &content[object_start + 1..object_end];
    if let Some((array_start, array_end)) =
        find_metadata_array(content, object_start, object_end, metadata)
    {
        let array_body = &content[array_start + 1..array_end];
        if array_body.split(',').any(|item| item.trim() == symbol) {
            return content.to_string();
        }
        let insert = if array_body.trim().is_empty() {
            symbol.to_string()
        } else if array_body.contains('\n') {
            format!(",\n    {symbol}")
        } else {
            format!(", {symbol}")
        };
        return insert_at(content, array_end, &insert);
    }

    let insert = if object_body.trim().is_empty() {
        format!("\n  {metadata}: [{symbol}]\n")
    } else if object_body.contains('\n') {
        let trailing_start = content[..object_end].trim_end().len();
        let separator = if content[..trailing_start].ends_with(',') {
            ""
        } else {
            ","
        };
        let insert = format!(
            "{separator}{}  {metadata}: [{symbol}]\n",
            &content[trailing_start..object_end]
        );
        let mut output = String::with_capacity(content.len() + insert.len());
        output.push_str(&content[..trailing_start]);
        output.push_str(&insert);
        output.push_str(&content[object_end..]);
        return output;
    } else {
        format!(", {metadata}: [{symbol}]")
    };
    insert_at(content, object_end, &insert)
}

fn find_module_in_dir(dir: &Path) -> Option<PathBuf> {
    fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .find_map(|entry| {
            let path = entry.path();
            let name = path.file_name()?.to_string_lossy();
            (name.ends_with(".module.ts") || name.ends_with(".module.js")).then_some(path)
        })
}

fn compute_symbol(options: &DeclarationOptions) -> String {
    if let Some(symbol) = &options.symbol {
        return symbol.clone();
    }
    if let Some(class_name) = &options.class_name {
        return class_name.clone();
    }
    match &options.element_type {
        Some(element_type) => format!("{}{}", classify(&options.name), capitalize(element_type)),
        None => classify(&options.name),
    }
}

fn compute_import_path(options: &DeclarationOptions) -> String {
    let mut import_target = options.path.join(&options.name);
    if let Some(element_type) = &options.element_type {
        import_target.set_file_name(format!("{}.{}", options.name, element_type));
    }
    relative_path(&options.module, &import_target)
}

fn find_module_object_start(content: &str) -> Option<usize> {
    let decorator = content.find("@Module")?;
    content[decorator..]
        .find('{')
        .map(|index| decorator + index)
}

fn find_metadata_array(
    content: &str,
    object_start: usize,
    object_end: usize,
    metadata: &str,
) -> Option<(usize, usize)> {
    let body = &content[object_start..object_end];
    let metadata_index = body.find(metadata)? + object_start;
    let array_start = content[metadata_index..].find('[')? + metadata_index;
    let array_end = find_matching_bracket(content, array_start)?;
    (array_end <= object_end).then_some((array_start, array_end))
}

fn find_matching_brace(content: &str, open_index: usize) -> Option<usize> {
    find_matching_delimiter(content, open_index, b'{', b'}')
}

fn find_matching_bracket(content: &str, open_index: usize) -> Option<usize> {
    find_matching_delimiter(content, open_index, b'[', b']')
}

fn find_matching_delimiter(content: &str, open_index: usize, open: u8, close: u8) -> Option<usize> {
    let bytes = content.as_bytes();
    let mut depth = 0usize;
    let mut in_string = false;
    let mut quote = b'\0';
    let mut escaped = false;
    for index in open_index..bytes.len() {
        let byte = bytes[index];
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == quote {
                in_string = false;
            }
            continue;
        }
        if byte == b'\'' || byte == b'"' || byte == b'`' {
            in_string = true;
            quote = byte;
        } else if byte == open {
            depth += 1;
        } else if byte == close {
            depth -= 1;
            if depth == 0 {
                return Some(index);
            }
        }
    }
    None
}

fn insert_at(content: &str, index: usize, value: &str) -> String {
    let mut output = String::with_capacity(content.len() + value.len());
    output.push_str(&content[..index]);
    output.push_str(value);
    output.push_str(&content[index..]);
    output
}

fn join_preserving_final_newline(lines: Vec<String>, final_newline: bool) -> String {
    let mut output = lines.join("\n");
    if final_newline {
        output.push('\n');
    }
    output
}

fn capitalize(input: &str) -> String {
    let mut chars = input.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declares_import_and_metadata() {
        let content = "import { Module } from '@nestjs/common';\n\n@Module({\n  controllers: []\n})\nexport class AppModule {}\n";
        let options = DeclarationOptions {
            metadata: "controllers".to_string(),
            element_type: Some("controller".to_string()),
            name: "cats".to_string(),
            class_name: None,
            path: PathBuf::from("src/cats"),
            module: PathBuf::from("src/app.module.ts"),
            symbol: None,
            static_options: None,
        };

        let updated = declare_module(content, &options);

        assert!(updated.contains("import { CatsController } from './cats/cats.controller';"));
        assert!(updated.contains("controllers: [CatsController]"));
    }
}
