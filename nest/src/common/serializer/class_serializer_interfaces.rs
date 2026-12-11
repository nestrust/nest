//! Port path for upstream `packages/common/serializer/class-serializer.interfaces`.

use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClassSerializerOptions {
    pub strategy: Option<String>,
    pub groups: Vec<String>,
    pub version: Option<String>,
    pub exclude_prefixes: Vec<String>,
    pub ignore_decorators: bool,
    pub expose_default_values: bool,
    pub expose_unset_fields: Option<bool>,
    pub exclude_extraneous_values: bool,
    pub type_name: Option<String>,
}

pub type ClassSerializerContextOptions = ClassSerializerOptions;

impl ClassSerializerOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_strategy(mut self, strategy: impl Into<String>) -> Self {
        self.strategy = Some(strategy.into());
        self
    }

    pub fn with_group(mut self, group: impl Into<String>) -> Self {
        self.groups.push(group.into());
        self
    }

    pub fn with_version(mut self, version: impl Into<String>) -> Self {
        self.version = Some(version.into());
        self
    }

    pub fn with_exclude_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.exclude_prefixes.push(prefix.into());
        self
    }

    pub fn ignore_decorators(mut self) -> Self {
        self.ignore_decorators = true;
        self
    }

    pub fn expose_default_values(mut self) -> Self {
        self.expose_default_values = true;
        self
    }

    pub fn expose_unset_fields(mut self, expose: bool) -> Self {
        self.expose_unset_fields = Some(expose);
        self
    }

    pub fn exclude_extraneous_values(mut self) -> Self {
        self.exclude_extraneous_values = true;
        self
    }

    pub fn with_type(mut self, type_name: impl Into<String>) -> Self {
        self.type_name = Some(type_name.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlainValue {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<PlainValue>),
    Object(BTreeMap<String, PlainValue>),
    StreamableFile,
}

impl PlainValue {
    pub fn object(entries: impl IntoIterator<Item = (impl Into<String>, PlainValue)>) -> Self {
        Self::Object(
            entries
                .into_iter()
                .map(|(key, value)| (key.into(), value))
                .collect(),
        )
    }

    pub fn string(value: impl Into<String>) -> Self {
        Self::String(value.into())
    }

    pub fn number(value: impl Into<String>) -> Self {
        Self::Number(value.into())
    }

    pub(crate) fn is_object_like(&self) -> bool {
        matches!(self, Self::Array(_) | Self::Object(_))
    }
}
