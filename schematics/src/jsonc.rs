use std::collections::BTreeMap;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue {
    String(String),
    Bool(bool),
    Number(f64),
    Null,
}

pub fn strip_json_comments(source: &str) -> String {
    let bytes = source.as_bytes();
    let mut output = String::with_capacity(source.len());
    let mut index = 0;
    let mut in_string = false;
    let mut escaped = false;

    while index < bytes.len() {
        let byte = bytes[index];
        if in_string {
            output.push(byte as char);
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
            index += 1;
            continue;
        }

        if byte == b'"' {
            in_string = true;
            output.push('"');
            index += 1;
            continue;
        }

        if byte == b'/' && index + 1 < bytes.len() && bytes[index + 1] == b'/' {
            output.push(' ');
            output.push(' ');
            index += 2;
            while index < bytes.len() && bytes[index] != b'\n' {
                output.push(' ');
                index += 1;
            }
            continue;
        }

        if byte == b'/' && index + 1 < bytes.len() && bytes[index + 1] == b'*' {
            output.push(' ');
            output.push(' ');
            index += 2;
            while index + 1 < bytes.len() && !(bytes[index] == b'*' && bytes[index + 1] == b'/') {
                output.push(if bytes[index] == b'\n' { '\n' } else { ' ' });
                index += 1;
            }
            if index + 1 < bytes.len() {
                output.push(' ');
                output.push(' ');
                index += 2;
            }
            continue;
        }

        output.push(byte as char);
        index += 1;
    }

    output
}

pub fn parse_simple_object(source: &str) -> Result<BTreeMap<String, JsonValue>> {
    let stripped = strip_json_comments(source);
    Parser::new(&stripped).parse_object()
}

pub fn set_json_string_property(source: &str, key: &str, value: &str) -> Result<String> {
    set_top_level_property(source, key, &format_json_string(value))
}

pub fn set_json_bool_property(source: &str, key: &str, value: bool) -> Result<String> {
    set_top_level_property(source, key, if value { "true" } else { "false" })
}

pub fn set_json_number_property(
    source: &str,
    key: &str,
    value: impl std::fmt::Display,
) -> Result<String> {
    set_top_level_property(source, key, &value.to_string())
}

pub fn set_top_level_property(source: &str, key: &str, rendered_value: &str) -> Result<String> {
    let object =
        find_object_bounds(source).ok_or_else(|| "JSONC source must be an object".to_string())?;
    let rendered_key = format_json_string(key);

    if let Some(value_range) = find_top_level_property_value(source, object, key)? {
        let mut output = String::with_capacity(source.len() + rendered_value.len());
        output.push_str(&source[..value_range.start]);
        output.push_str(rendered_value);
        output.push_str(&source[value_range.end..]);
        return Ok(output);
    }

    insert_top_level_property(source, object, &rendered_key, rendered_value)
}

fn insert_top_level_property(
    source: &str,
    object: Range,
    rendered_key: &str,
    rendered_value: &str,
) -> Result<String> {
    let newline = detect_newline(source);
    let indent = detect_property_indent(&source[object.start + 1..object.end]).unwrap_or("  ");
    let inner = source[object.start + 1..object.end].trim();
    let mut output =
        String::with_capacity(source.len() + rendered_key.len() + rendered_value.len() + 8);

    output.push_str(&source[..object.end]);
    if inner.is_empty() {
        output.push_str(newline);
        output.push_str(indent);
        output.push_str(rendered_key);
        output.push_str(": ");
        output.push_str(rendered_value);
        output.push_str(newline);
    } else {
        let needs_comma = previous_significant_byte(source, object.end)
            .map(|byte| byte != b',' && byte != b'{')
            .unwrap_or(false);
        if needs_comma {
            output.push(',');
        }
        output.push_str(newline);
        output.push_str(indent);
        output.push_str(rendered_key);
        output.push_str(": ");
        output.push_str(rendered_value);
    }
    output.push_str(&source[object.end..]);
    Ok(output)
}

fn find_top_level_property_value(source: &str, object: Range, key: &str) -> Result<Option<Range>> {
    let bytes = source.as_bytes();
    let mut index = object.start + 1;

    while index < object.end {
        index = skip_ws_and_commas(source, index, object.end);
        if index >= object.end {
            break;
        }
        if bytes[index] != b'"' {
            index += 1;
            continue;
        }
        let (property_key, key_end) = parse_string_at(source, index)?;
        let colon = skip_ws(source, key_end, object.end);
        if colon >= object.end || bytes[colon] != b':' {
            index = key_end;
            continue;
        }
        let value_start = skip_ws(source, colon + 1, object.end);
        let value_end = find_value_end(source, value_start, object.end)?;
        if property_key == key {
            return Ok(Some(Range {
                start: value_start,
                end: value_end,
            }));
        }
        index = value_end;
    }

    Ok(None)
}

fn find_object_bounds(source: &str) -> Option<Range> {
    let bytes = source.as_bytes();
    let mut index = 0;
    while index < bytes.len() && bytes[index].is_ascii_whitespace() {
        index += 1;
    }
    if index >= bytes.len() || bytes[index] != b'{' {
        return None;
    }
    let end = find_matching(source, index, b'{', b'}')?;
    Some(Range { start: index, end })
}

fn find_value_end(source: &str, start: usize, limit: usize) -> Result<usize> {
    let bytes = source.as_bytes();
    if start >= limit {
        return Ok(start);
    }
    match bytes[start] {
        b'"' => Ok(parse_string_at(source, start)?.1),
        b'{' => find_matching(source, start, b'{', b'}')
            .map(|index| index + 1)
            .ok_or_else(|| "unterminated object value".into()),
        b'[' => find_matching(source, start, b'[', b']')
            .map(|index| index + 1)
            .ok_or_else(|| "unterminated array value".into()),
        _ => {
            let mut index = start;
            while index < limit && bytes[index] != b',' && bytes[index] != b'}' {
                index += 1;
            }
            Ok(trim_ascii_end(source, start, index))
        }
    }
}

fn find_matching(source: &str, open_index: usize, open: u8, close: u8) -> Option<usize> {
    let bytes = source.as_bytes();
    let mut depth = 0usize;
    let mut index = open_index;
    let mut in_string = false;
    let mut escaped = false;
    let mut in_line_comment = false;
    let mut in_block_comment = false;

    while index < bytes.len() {
        let byte = bytes[index];
        if in_line_comment {
            in_line_comment = byte != b'\n';
            index += 1;
            continue;
        }
        if in_block_comment {
            if byte == b'*' && index + 1 < bytes.len() && bytes[index + 1] == b'/' {
                in_block_comment = false;
                index += 2;
            } else {
                index += 1;
            }
            continue;
        }
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
            index += 1;
            continue;
        }
        if byte == b'/' && index + 1 < bytes.len() && bytes[index + 1] == b'/' {
            in_line_comment = true;
            index += 2;
            continue;
        }
        if byte == b'/' && index + 1 < bytes.len() && bytes[index + 1] == b'*' {
            in_block_comment = true;
            index += 2;
            continue;
        }
        if byte == b'"' {
            in_string = true;
        } else if byte == open {
            depth += 1;
        } else if byte == close {
            depth -= 1;
            if depth == 0 {
                return Some(index);
            }
        }
        index += 1;
    }

    None
}

fn parse_string_at(source: &str, start: usize) -> Result<(String, usize)> {
    let bytes = source.as_bytes();
    if start >= bytes.len() || bytes[start] != b'"' {
        return Err("expected string".into());
    }
    let mut output = String::new();
    let mut index = start + 1;
    while index < bytes.len() {
        match bytes[index] {
            b'"' => return Ok((output, index + 1)),
            b'\\' => {
                index += 1;
                if index >= bytes.len() {
                    return Err("unterminated escape sequence".into());
                }
                match bytes[index] {
                    b'"' => output.push('"'),
                    b'\\' => output.push('\\'),
                    b'/' => output.push('/'),
                    b'b' => output.push('\u{0008}'),
                    b'f' => output.push('\u{000c}'),
                    b'n' => output.push('\n'),
                    b'r' => output.push('\r'),
                    b't' => output.push('\t'),
                    value => output.push(value as char),
                }
            }
            value => output.push(value as char),
        }
        index += 1;
    }
    Err("unterminated string".into())
}

fn format_json_string(value: &str) -> String {
    let mut output = String::with_capacity(value.len() + 2);
    output.push('"');
    for char in value.chars() {
        match char {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            value => output.push(value),
        }
    }
    output.push('"');
    output
}

fn skip_ws(source: &str, mut index: usize, limit: usize) -> usize {
    let bytes = source.as_bytes();
    while index < limit && bytes[index].is_ascii_whitespace() {
        index += 1;
    }
    index
}

fn skip_ws_and_commas(source: &str, mut index: usize, limit: usize) -> usize {
    let bytes = source.as_bytes();
    while index < limit && (bytes[index].is_ascii_whitespace() || bytes[index] == b',') {
        index += 1;
    }
    index
}

fn trim_ascii_end(source: &str, start: usize, mut end: usize) -> usize {
    let bytes = source.as_bytes();
    while end > start && bytes[end - 1].is_ascii_whitespace() {
        end -= 1;
    }
    end
}

fn previous_significant_byte(source: &str, mut index: usize) -> Option<u8> {
    let bytes = source.as_bytes();
    while index > 0 {
        index -= 1;
        if !bytes[index].is_ascii_whitespace() {
            return Some(bytes[index]);
        }
    }
    None
}

fn detect_newline(source: &str) -> &str {
    if source.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    }
}

fn detect_property_indent(body: &str) -> Option<&str> {
    for line in body.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('"') {
            let indent_len = line.len() - trimmed.len();
            return Some(&line[..indent_len]);
        }
    }
    None
}

#[derive(Debug, Clone, Copy)]
struct Range {
    start: usize,
    end: usize,
}

struct Parser<'a> {
    source: &'a str,
    index: usize,
}

impl<'a> Parser<'a> {
    fn new(source: &'a str) -> Self {
        Self { source, index: 0 }
    }

    fn parse_object(&mut self) -> Result<BTreeMap<String, JsonValue>> {
        let mut output = BTreeMap::new();
        self.skip_ws();
        self.expect(b'{')?;
        loop {
            self.skip_ws();
            if self.consume(b'}') {
                break;
            }
            let key = self.parse_string()?;
            self.skip_ws();
            self.expect(b':')?;
            self.skip_ws();
            let value = self.parse_value()?;
            output.insert(key, value);
            self.skip_ws();
            if self.consume(b',') {
                continue;
            }
            self.expect(b'}')?;
            break;
        }
        Ok(output)
    }

    fn parse_value(&mut self) -> Result<JsonValue> {
        let bytes = self.source.as_bytes();
        if self.index >= bytes.len() {
            return Err("expected value".into());
        }
        match bytes[self.index] {
            b'"' => Ok(JsonValue::String(self.parse_string()?)),
            b't' if self.consume_keyword("true") => Ok(JsonValue::Bool(true)),
            b'f' if self.consume_keyword("false") => Ok(JsonValue::Bool(false)),
            b'n' if self.consume_keyword("null") => Ok(JsonValue::Null),
            b'-' | b'0'..=b'9' => self.parse_number(),
            _ => Err(format!("unsupported JSON value near byte {}", self.index).into()),
        }
    }

    fn parse_string(&mut self) -> Result<String> {
        let (value, end) = parse_string_at(self.source, self.index)?;
        self.index = end;
        Ok(value)
    }

    fn parse_number(&mut self) -> Result<JsonValue> {
        let start = self.index;
        let bytes = self.source.as_bytes();
        while self.index < bytes.len()
            && matches!(
                bytes[self.index],
                b'-' | b'+' | b'.' | b'0'..=b'9' | b'e' | b'E'
            )
        {
            self.index += 1;
        }
        Ok(JsonValue::Number(self.source[start..self.index].parse()?))
    }

    fn skip_ws(&mut self) {
        self.index = skip_ws(self.source, self.index, self.source.len());
    }

    fn expect(&mut self, byte: u8) -> Result<()> {
        if self.consume(byte) {
            Ok(())
        } else {
            Err(format!("expected '{}' near byte {}", byte as char, self.index).into())
        }
    }

    fn consume(&mut self, byte: u8) -> bool {
        if self.index < self.source.len() && self.source.as_bytes()[self.index] == byte {
            self.index += 1;
            true
        } else {
            false
        }
    }

    fn consume_keyword(&mut self, keyword: &str) -> bool {
        if self.source[self.index..].starts_with(keyword) {
            self.index += keyword.len();
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_comments_without_touching_strings() {
        let source = r#"{ "url": "https://example.test", /* block */ "ok": true // line
}"#;
        let stripped = strip_json_comments(source);
        assert!(stripped.contains(r#""https://example.test""#));
        assert!(!stripped.contains("block"));
        assert!(!stripped.contains("line"));
    }

    #[test]
    fn parses_simple_top_level_object() {
        let parsed =
            parse_simple_object(r#"{ "name": "api", "strict": true, "port": 3000 }"#).unwrap();
        assert_eq!(parsed["name"], JsonValue::String("api".to_string()));
        assert_eq!(parsed["strict"], JsonValue::Bool(true));
        assert_eq!(parsed["port"], JsonValue::Number(3000.0));
    }

    #[test]
    fn sets_existing_and_new_top_level_property() {
        let source = "{\n  \"name\": \"old\"\n}\n";
        let changed = set_json_string_property(source, "name", "new").unwrap();
        assert!(changed.contains("\"name\": \"new\""));
        let changed = set_json_bool_property(&changed, "monorepo", true).unwrap();
        assert!(changed.contains(",\n  \"monorepo\": true"));
    }
}
