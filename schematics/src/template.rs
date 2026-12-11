use std::collections::BTreeMap;

use crate::{TransformedOptions, camelize, classify, normalize_to_kebab_or_snake_case, singular};

#[derive(Debug, Clone)]
struct Branch {
    parent_active: bool,
    current_active: bool,
    branch_taken: bool,
}

pub fn render_template(template: &str, options: &TransformedOptions) -> String {
    let values = template_values(options);
    let mut output = String::new();
    let mut offset = 0usize;
    let mut branches = Vec::new();

    while let Some(open) = template[offset..].find("<%") {
        let open = offset + open;
        if is_active(&branches) {
            output.push_str(&replace_legacy_tokens(
                &template[offset..open],
                options,
                &values,
            ));
        }

        let directive_start = open + 2;
        let Some(close) = template[directive_start..].find("%>") else {
            if is_active(&branches) {
                output.push_str(&replace_legacy_tokens(&template[open..], options, &values));
            }
            return output;
        };
        let close = directive_start + close;
        let directive = template[directive_start..close].trim();
        if let Some(expression) = directive.strip_prefix('=') {
            if is_active(&branches) {
                output.push_str(&eval_expression(expression.trim(), options, &values));
            }
        } else {
            handle_control(directive, options, &values, &mut branches);
        }
        offset = close + 2;
    }

    if is_active(&branches) {
        output.push_str(&replace_legacy_tokens(
            &template[offset..],
            options,
            &values,
        ));
    }
    output
}

fn handle_control(
    directive: &str,
    options: &TransformedOptions,
    values: &BTreeMap<String, String>,
    branches: &mut Vec<Branch>,
) {
    let directive = directive.trim();
    if directive.is_empty() {
        return;
    }

    if let Some(rest) = directive.strip_prefix('}') {
        let rest = rest.trim();
        if let Some(condition) = else_if_condition(rest) {
            apply_else_if(condition, options, values, branches);
        } else if rest.starts_with("else") {
            apply_else(branches);
        } else {
            branches.pop();
        }
        return;
    }

    if let Some(condition) = if_condition(directive) {
        let parent_active = is_active(branches);
        let condition_value = eval_condition(condition, options, values);
        branches.push(Branch {
            parent_active,
            current_active: parent_active && condition_value,
            branch_taken: condition_value,
        });
    }
}

fn apply_else_if(
    condition: &str,
    options: &TransformedOptions,
    values: &BTreeMap<String, String>,
    branches: &mut [Branch],
) {
    let Some(branch) = branches.last_mut() else {
        return;
    };
    let condition_value = !branch.branch_taken && eval_condition(condition, options, values);
    branch.current_active = branch.parent_active && condition_value;
    branch.branch_taken = branch.branch_taken || condition_value;
}

fn apply_else(branches: &mut [Branch]) {
    let Some(branch) = branches.last_mut() else {
        return;
    };
    let condition_value = !branch.branch_taken;
    branch.current_active = branch.parent_active && condition_value;
    branch.branch_taken = true;
}

fn if_condition(directive: &str) -> Option<&str> {
    if !directive.starts_with("if") {
        return None;
    }
    condition_between_parens(directive.strip_prefix("if")?.trim())
}

fn else_if_condition(directive: &str) -> Option<&str> {
    if !directive.starts_with("else if") {
        return None;
    }
    condition_between_parens(directive.strip_prefix("else if")?.trim())
}

fn condition_between_parens(source: &str) -> Option<&str> {
    let open = source.find('(')?;
    let close = matching_paren(source, open)?;
    Some(source[open + 1..close].trim())
}

fn matching_paren(source: &str, open: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut quote = None;
    let mut escaped = false;
    for (index, char) in source.char_indices().skip_while(|(index, _)| *index < open) {
        if let Some(active_quote) = quote {
            if escaped {
                escaped = false;
            } else if char == '\\' {
                escaped = true;
            } else if char == active_quote {
                quote = None;
            }
            continue;
        }
        match char {
            '\'' | '"' => quote = Some(char),
            '(' => depth += 1,
            ')' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(index);
                }
            }
            _ => {}
        }
    }
    None
}

fn eval_condition(
    condition: &str,
    options: &TransformedOptions,
    values: &BTreeMap<String, String>,
) -> bool {
    let condition = trim_outer_parens(condition.trim());
    let or_parts = split_top_level(condition, "||");
    if or_parts.len() > 1 {
        return or_parts
            .iter()
            .any(|part| eval_condition(part, options, values));
    }

    let and_parts = split_top_level(condition, "&&");
    if and_parts.len() > 1 {
        return and_parts
            .iter()
            .all(|part| eval_condition(part, options, values));
    }

    if let Some((left, right)) = split_binary(condition, "===") {
        return eval_value(left, options, values) == eval_value(right, options, values);
    }
    if let Some((left, right)) = split_binary(condition, "!==") {
        return eval_value(left, options, values) != eval_value(right, options, values);
    }

    truthy(&eval_value(condition, options, values))
}

fn eval_expression(
    expression: &str,
    options: &TransformedOptions,
    values: &BTreeMap<String, String>,
) -> String {
    let expression = expression.trim();
    if let Some((function, argument)) = function_call(expression) {
        let value = eval_expression(argument, options, values);
        return match function {
            "classify" => classify(&value),
            "dasherize" => normalize_to_kebab_or_snake_case(&value),
            "snake" => snake_case(&value),
            "camelize" => camelize(&value),
            "lowercased" => lowercased(&value),
            "singular" => singular(&value),
            "ent" => format!("{value}.entity"),
            _ => String::new(),
        };
    }
    eval_value(expression, options, values)
}

fn function_call(expression: &str) -> Option<(&str, &str)> {
    let open = expression.find('(')?;
    if !expression.ends_with(')') {
        return None;
    }
    let function = expression[..open].trim();
    if function.is_empty() {
        return None;
    }
    Some((function, expression[open + 1..expression.len() - 1].trim()))
}

fn eval_value(
    value: &str,
    options: &TransformedOptions,
    values: &BTreeMap<String, String>,
) -> String {
    let value = trim_outer_parens(value.trim());
    if let Some(unquoted) = quoted(value) {
        return unquoted.to_string();
    }
    match value {
        "true" => "true".to_string(),
        "false" => "false".to_string(),
        "spec" => options.spec.to_string(),
        key => values.get(key).cloned().unwrap_or_default(),
    }
}

fn replace_legacy_tokens(
    input: &str,
    options: &TransformedOptions,
    values: &BTreeMap<String, String>,
) -> String {
    let mut output = input.to_string();
    output = output.replace(
        "__name@singular@ent__",
        &format!("{}.entity", singular(&options.name)),
    );
    output = output.replace("__name@singular__", &singular(&options.name));
    output = output.replace(
        "@singular@ent",
        &format!("{}.entity", singular(&options.name)),
    );
    output = output.replace("@singular@", &singular(&options.name));
    for (key, value) in values {
        output = output.replace(&format!("__{key}__"), value);
    }
    output
}

fn template_values(options: &TransformedOptions) -> BTreeMap<String, String> {
    let mut values = options.extra.clone();
    values.insert("name".to_string(), options.name.clone());
    values.insert("className".to_string(), options.class_name.clone());
    values.insert("language".to_string(), options.language.clone());
    values.insert(
        "specFileSuffix".to_string(),
        options.spec_file_suffix.clone(),
    );
    values
}

fn lowercased(value: &str) -> String {
    let classified = classify(value);
    let mut chars = classified.chars();
    match chars.next() {
        Some(first) => first.to_lowercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

fn snake_case(value: &str) -> String {
    normalize_to_kebab_or_snake_case(value).replace('-', "_")
}

fn truthy(value: &str) -> bool {
    let value = value.trim();
    !value.is_empty() && value != "false" && value != "0"
}

fn quoted(value: &str) -> Option<&str> {
    let bytes = value.as_bytes();
    if bytes.len() >= 2
        && ((bytes[0] == b'\'' && bytes[bytes.len() - 1] == b'\'')
            || (bytes[0] == b'"' && bytes[bytes.len() - 1] == b'"'))
    {
        Some(&value[1..value.len() - 1])
    } else {
        None
    }
}

fn trim_outer_parens(value: &str) -> &str {
    let mut output = value.trim();
    loop {
        if !(output.starts_with('(') && output.ends_with(')')) {
            return output;
        }
        if matching_paren(output, 0) == Some(output.len() - 1) {
            output = output[1..output.len() - 1].trim();
        } else {
            return output;
        }
    }
}

fn split_binary<'a>(source: &'a str, operator: &str) -> Option<(&'a str, &'a str)> {
    let parts = split_top_level(source, operator);
    if parts.len() == 2 {
        Some((parts[0], parts[1]))
    } else {
        None
    }
}

fn split_top_level<'a>(source: &'a str, delimiter: &str) -> Vec<&'a str> {
    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut depth = 0usize;
    let mut quote = None;
    let mut escaped = false;
    let mut index = 0usize;

    while index < source.len() {
        let char = source[index..].chars().next().unwrap();
        if let Some(active_quote) = quote {
            if escaped {
                escaped = false;
            } else if char == '\\' {
                escaped = true;
            } else if char == active_quote {
                quote = None;
            }
            index += char.len_utf8();
            continue;
        }

        match char {
            '\'' | '"' => quote = Some(char),
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 && source[index..].starts_with(delimiter) => {
                parts.push(source[start..index].trim());
                index += delimiter.len();
                start = index;
                continue;
            }
            _ => {}
        }
        index += char.len_utf8();
    }
    parts.push(source[start..].trim());
    parts
}

fn is_active(branches: &[Branch]) -> bool {
    branches
        .last()
        .map(|branch| branch.current_active)
        .unwrap_or(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn options(extra: &[(&str, &str)]) -> TransformedOptions {
        TransformedOptions {
            schematic: "resource".to_string(),
            name: "cats".to_string(),
            class_name: "cats".to_string(),
            path: PathBuf::from("src/cats"),
            language: "ts".to_string(),
            spec: true,
            spec_file_suffix: "spec".to_string(),
            extra: extra
                .iter()
                .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
                .collect(),
        }
    }

    #[test]
    fn renders_legacy_tokens_and_expressions() {
        let rendered = render_template(
            "__name__ __specFileSuffix__ __name@singular__.ts __name@singular@ent__.ts <%= lowercased(singular(classify(name))) %>",
            &options(&[]),
        );
        assert_eq!(rendered, "cats spec cat.ts cat.entity.ts cat");
    }

    #[test]
    fn renders_if_else_if_else_blocks() {
        let rendered = render_template(
            "<% if (crud && type === 'rest') { %>rest<% } else if (type === 'microservice') { %>micro<% } else { %>other<% } %>",
            &options(&[("crud", "true"), ("type", "microservice")]),
        );
        assert_eq!(rendered, "micro");
    }

    #[test]
    fn renders_or_and_not_equals_conditions() {
        let rendered = render_template(
            "<% if ((type === 'microservice' || type === 'ws') && crud) { %>id<% } %><% if (type !== 'rest') { %> not-rest<% } %>",
            &options(&[("crud", "true"), ("type", "ws")]),
        );
        assert_eq!(rendered, "id not-rest");
    }
}
