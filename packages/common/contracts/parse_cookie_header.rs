use std::collections::BTreeMap;
pub type CookieRecord = BTreeMap<String, String>;
pub fn parseCookieHeader(header: Option<&[&str]>) -> CookieRecord {
    let mut cookies = CookieRecord::new();
    let Some(header) = header else {
        return cookies;
    };
    for pair in header.iter().flat_map(|line| line.split(';')) {
        let Some((name, value)) = pair.split_once('=') else {
            continue;
        };
        let name = trimWhitespace(name);
        if name.is_empty() || cookies.contains_key(name) {
            continue;
        }
        let mut value = trimWhitespace(value);
        if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') {
            value = &value[1..value.len() - 1];
        }
        cookies.insert(name.to_owned(), safeDecode(value));
    }
    cookies
}
fn trimWhitespace(input: &str) -> &str {
    input.trim_matches(isWhitespace)
}
fn isWhitespace(c: char) -> bool {
    c == ' ' || c == '\t'
}
fn safeDecode(value: &str) -> String {
    if !value.contains('%') {
        return value.to_owned();
    }
    let bytes = value.as_bytes();
    let mut result = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'%' {
            result.push(bytes[i]);
            i += 1;
            continue;
        }
        let Some(hex) = bytes.get(i + 1..i + 3) else {
            return value.to_owned();
        };
        let Some(a) = char::from(hex[0]).to_digit(16) else {
            return value.to_owned();
        };
        let Some(b) = char::from(hex[1]).to_digit(16) else {
            return value.to_owned();
        };
        result.push((a * 16 + b) as u8);
        i += 3;
    }
    String::from_utf8(result).unwrap_or_else(|_| value.to_owned())
}
