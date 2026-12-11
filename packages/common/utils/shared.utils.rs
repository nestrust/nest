use crate::HttpValue;

pub fn isObject(value: &HttpValue) -> bool {
    matches!(value, HttpValue::Object(_) | HttpValue::Array(_))
}
pub fn isPlainObject(value: &HttpValue) -> bool {
    matches!(value, HttpValue::Object(_))
}
pub fn isString(value: &HttpValue) -> bool {
    matches!(value, HttpValue::String(_))
}
pub fn isNumber(value: &HttpValue) -> bool {
    matches!(
        value,
        HttpValue::Number(_) | HttpValue::Integer(_) | HttpValue::Unsigned(_)
    )
}
pub fn isUndefined<T>(value: Option<&T>) -> bool {
    value.is_none()
}
pub fn isNil(value: Option<&HttpValue>) -> bool {
    value.is_none_or(|value| matches!(value, HttpValue::Null))
}
pub fn isConstructor(value: &str) -> bool {
    value == "constructor"
}
pub fn isEmpty(value: &HttpValue) -> bool {
    match value {
        HttpValue::Null => true,
        HttpValue::String(value) => value.is_empty(),
        HttpValue::Array(value) => value.is_empty(),
        HttpValue::Object(value) => value.is_empty(),
        HttpValue::Bytes(value) => value.is_empty(),
        _ => false,
    }
}
pub fn isEmptyArray(value: &HttpValue) -> bool {
    matches!(value, HttpValue::Array(values) if values.is_empty())
}
pub fn addLeadingSlash(path: &str) -> String {
    if path.is_empty() || path.starts_with('/') {
        path.to_owned()
    } else {
        format!("/{path}")
    }
}
pub fn normalizePath(path: &str) -> String {
    let mut normalized = String::new();
    for segment in path.split('/').filter(|segment| !segment.is_empty()) {
        normalized.push('/');
        normalized.push_str(segment);
    }
    if normalized.is_empty() {
        "/".into()
    } else {
        normalized
    }
}
pub fn stripEndSlash(path: &str) -> &str {
    path.strip_suffix('/').unwrap_or(path)
}
