//! Source: nestjs-upstream/packages/common/utils/shared.utils.ts.

use std::collections::BTreeMap;

pub fn add_leading_slash(path: impl AsRef<str>) -> String {
    let path = path.as_ref();

    if path.is_empty() || path.starts_with('/') || path.starts_with("{/") {
        path.to_owned()
    } else {
        format!("/{path}")
    }
}

pub fn strip_end_slash(path: impl AsRef<str>) -> String {
    let path = path.as_ref();

    path.strip_suffix('/').unwrap_or(path).to_owned()
}

pub fn normalize_path(path: impl AsRef<str>) -> String {
    let path = path.as_ref();

    if path.is_empty() {
        return "/".to_owned();
    }

    let without_trailing = path.trim_end_matches('/');
    if without_trailing.is_empty() {
        return "/".to_owned();
    }
    let with_leading = add_leading_slash(without_trailing);
    collapse_slashes(&with_leading)
}

fn collapse_slashes(path: &str) -> String {
    let mut normalized = String::with_capacity(path.len());
    let mut previous_was_slash = false;

    for character in path.chars() {
        if character == '/' {
            if !previous_was_slash {
                normalized.push(character);
            }
            previous_was_slash = true;
        } else {
            normalized.push(character);
            previous_was_slash = false;
        }
    }

    normalized
}

#[derive(Debug, Clone, PartialEq)]
pub enum SharedValue {
    Undefined,
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Symbol(String),
    Function(String),
    Array(Vec<SharedValue>),
    PlainObject(BTreeMap<String, SharedValue>),
    Object(String),
}

impl From<&str> for SharedValue {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<String> for SharedValue {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<bool> for SharedValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<f64> for SharedValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

pub fn is_undefined(value: &SharedValue) -> bool {
    matches!(value, SharedValue::Undefined)
}

pub fn is_nil(value: &SharedValue) -> bool {
    is_undefined(value) || matches!(value, SharedValue::Null)
}

pub fn is_object(value: &SharedValue) -> bool {
    matches!(
        value,
        SharedValue::Array(_) | SharedValue::PlainObject(_) | SharedValue::Object(_)
    )
}

pub fn is_plain_object(value: &SharedValue) -> bool {
    matches!(value, SharedValue::PlainObject(_))
}

pub fn is_function(value: &SharedValue) -> bool {
    matches!(value, SharedValue::Function(_))
}

pub fn is_string(value: &SharedValue) -> bool {
    matches!(value, SharedValue::String(_))
}

pub fn is_number(value: &SharedValue) -> bool {
    matches!(value, SharedValue::Number(_))
}

pub fn is_constructor(value: &str) -> bool {
    value == "constructor"
}

pub fn is_symbol(value: &SharedValue) -> bool {
    matches!(value, SharedValue::Symbol(_))
}

pub trait IsEmptyInput {
    fn is_empty_input(&self) -> bool;
}

impl<T> IsEmptyInput for &[T] {
    fn is_empty_input(&self) -> bool {
        <[T]>::is_empty(self)
    }
}

impl<T, const N: usize> IsEmptyInput for &[T; N] {
    fn is_empty_input(&self) -> bool {
        N == 0
    }
}

impl<T> IsEmptyInput for Vec<T> {
    fn is_empty_input(&self) -> bool {
        self.is_empty()
    }
}

impl<T> IsEmptyInput for Option<&[T]> {
    fn is_empty_input(&self) -> bool {
        self.is_none_or(<[T]>::is_empty)
    }
}

impl<T> IsEmptyInput for Option<Vec<T>> {
    fn is_empty_input(&self) -> bool {
        self.as_ref().is_none_or(Vec::is_empty)
    }
}

impl IsEmptyInput for &SharedValue {
    fn is_empty_input(&self) -> bool {
        match self {
            SharedValue::Array(values) => values.is_empty(),
            SharedValue::String(value) => value.is_empty(),
            SharedValue::Undefined | SharedValue::Null => true,
            _ => false,
        }
    }
}

pub fn is_empty(value: impl IsEmptyInput) -> bool {
    value.is_empty_input()
}
