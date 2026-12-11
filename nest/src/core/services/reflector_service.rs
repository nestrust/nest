//! Port of upstream `packages/core/services/reflector.service.ts`.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::common::utils::random_string_generator;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReflectorValue {
    Null,
    Bool(bool),
    Number(i64),
    String(String),
    Array(Vec<ReflectorValue>),
    Object(BTreeMap<String, ReflectorValue>),
}

impl ReflectorValue {
    pub fn object(entries: impl IntoIterator<Item = (impl Into<String>, ReflectorValue)>) -> Self {
        Self::Object(
            entries
                .into_iter()
                .map(|(key, value)| (key.into(), value))
                .collect(),
        )
    }

    fn nullish_to_empty_object(self) -> Self {
        match self {
            Self::Null => Self::Object(BTreeMap::new()),
            value => value,
        }
    }
}

impl From<&str> for ReflectorValue {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<String> for ReflectorValue {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<i64> for ReflectorValue {
    fn from(value: i64) -> Self {
        Self::Number(value)
    }
}

impl From<bool> for ReflectorValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl<T> From<Vec<T>> for ReflectorValue
where
    T: Into<ReflectorValue>,
{
    fn from(value: Vec<T>) -> Self {
        Self::Array(value.into_iter().map(Into::into).collect())
    }
}

pub type ReflectorTransform = Arc<dyn Fn(ReflectorValue) -> ReflectorValue + Send + Sync>;

#[derive(Clone, Default)]
pub struct CreateDecoratorOptions {
    pub key: Option<String>,
    pub transform: Option<ReflectorTransform>,
}

impl CreateDecoratorOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn transform(
        mut self,
        transform: impl Fn(ReflectorValue) -> ReflectorValue + Send + Sync + 'static,
    ) -> Self {
        self.transform = Some(Arc::new(transform));
        self
    }
}

#[derive(Clone)]
pub struct ReflectableDecorator {
    key: String,
    transform: Option<ReflectorTransform>,
}

impl ReflectableDecorator {
    pub const KEY_FIELD: &'static str = "KEY";

    pub fn key(&self) -> &str {
        &self.key
    }

    pub fn apply(
        &self,
        reflector: &mut Reflector,
        target: impl Into<String>,
        value: ReflectorValue,
    ) {
        let value = match &self.transform {
            Some(transform) => transform(value),
            None => value,
        }
        .nullish_to_empty_object();
        reflector.define_metadata(self.key(), target, value);
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Reflector {
    metadata: BTreeMap<String, BTreeMap<String, ReflectorValue>>,
}

impl Reflector {
    /// Port of `packages/core/services/reflector.service.ts#createDecorator`.
    pub fn create_decorator(options: CreateDecoratorOptions) -> ReflectableDecorator {
        ReflectableDecorator {
            key: options.key.unwrap_or_else(random_string_generator),
            transform: options.transform,
        }
    }

    pub fn create_decorator_with_key(key: impl Into<String>) -> ReflectableDecorator {
        Self::create_decorator(CreateDecoratorOptions::new().key(key))
    }

    pub fn define_metadata(
        &mut self,
        metadata_key: impl Into<String>,
        target: impl Into<String>,
        value: ReflectorValue,
    ) {
        self.metadata
            .entry(target.into())
            .or_default()
            .insert(metadata_key.into(), value);
    }

    pub fn get(
        &self,
        metadata_key: impl AsRef<str>,
        target: impl AsRef<str>,
    ) -> Option<&ReflectorValue> {
        self.metadata
            .get(target.as_ref())
            .and_then(|target_metadata| target_metadata.get(metadata_key.as_ref()))
    }

    pub fn get_by_decorator(
        &self,
        decorator: &ReflectableDecorator,
        target: impl AsRef<str>,
    ) -> Option<&ReflectorValue> {
        self.get(decorator.key(), target)
    }

    pub fn get_all(
        &self,
        metadata_key: impl AsRef<str>,
        targets: &[impl AsRef<str>],
    ) -> Vec<Option<ReflectorValue>> {
        targets
            .iter()
            .map(|target| self.get(metadata_key.as_ref(), target.as_ref()).cloned())
            .collect()
    }

    pub fn get_all_by_decorator(
        &self,
        decorator: &ReflectableDecorator,
        targets: &[impl AsRef<str>],
    ) -> Vec<Option<ReflectorValue>> {
        self.get_all(decorator.key(), targets)
    }

    /// Port of `Reflector#getAllAndMerge`.
    pub fn get_all_and_merge(
        &self,
        metadata_key: impl AsRef<str>,
        targets: &[impl AsRef<str>],
    ) -> ReflectorValue {
        let metadata_collection = self
            .get_all(metadata_key, targets)
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();

        if metadata_collection.is_empty() {
            return ReflectorValue::Array(Vec::new());
        }
        if metadata_collection.len() == 1 {
            let value = metadata_collection.into_iter().next().unwrap();
            return match value {
                ReflectorValue::Object(_) => value,
                value => ReflectorValue::Array(vec![value]),
            };
        }

        metadata_collection
            .into_iter()
            .reduce(merge_reflector_values)
            .unwrap_or_else(|| ReflectorValue::Array(Vec::new()))
    }

    pub fn get_all_and_override(
        &self,
        metadata_key: impl AsRef<str>,
        targets: &[impl AsRef<str>],
    ) -> Option<ReflectorValue> {
        for target in targets {
            if let Some(value) = self.get(metadata_key.as_ref(), target.as_ref()) {
                return Some(value.clone());
            }
        }
        None
    }
}

fn merge_reflector_values(a: ReflectorValue, b: ReflectorValue) -> ReflectorValue {
    match (a, b) {
        (ReflectorValue::Array(mut left), ReflectorValue::Array(right)) => {
            left.extend(right);
            ReflectorValue::Array(left)
        }
        (ReflectorValue::Array(mut left), right) => {
            left.push(right);
            ReflectorValue::Array(left)
        }
        (ReflectorValue::Object(mut left), ReflectorValue::Object(right)) => {
            left.extend(right);
            ReflectorValue::Object(left)
        }
        (left, right) => ReflectorValue::Array(vec![left, right]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reflector_get_reads_metadata_by_key_and_decorator() {
        let mut reflector = Reflector::default();
        let decorator = Reflector::create_decorator_with_key("custom");

        reflector.define_metadata("key", "Test1", "value".into());
        decorator.apply(&mut reflector, "Test2", vec!["value"].into());

        assert_eq!(reflector.get("key", "Test1"), Some(&"value".into()));
        assert_eq!(
            reflector.get_by_decorator(&decorator, "Test2"),
            Some(&ReflectorValue::Array(vec!["value".into()]))
        );
        assert_eq!(decorator.key(), "custom");
    }

    #[test]
    fn reflector_create_decorator_applies_transform_and_nullish_default() {
        let mut reflector = Reflector::default();
        let transform_decorator =
            Reflector::create_decorator(CreateDecoratorOptions::new().key("len").transform(
                |value| match value {
                    ReflectorValue::Array(values) => ReflectorValue::Number(values.len() as i64),
                    _ => ReflectorValue::Number(0),
                },
            ));
        let empty_decorator = Reflector::create_decorator_with_key("empty");

        transform_decorator.apply(&mut reflector, "TestTransform", vec!["a", "b", "c"].into());
        empty_decorator.apply(&mut reflector, "TestEmpty", ReflectorValue::Null);

        assert_eq!(
            reflector.get_by_decorator(&transform_decorator, "TestTransform"),
            Some(&ReflectorValue::Number(3))
        );
        assert_eq!(
            reflector.get_by_decorator(&empty_decorator, "TestEmpty"),
            Some(&ReflectorValue::Object(BTreeMap::new()))
        );
    }

    #[test]
    fn reflector_get_all_merge_and_override_follow_upstream_order() {
        let mut reflector = Reflector::default();
        reflector.define_metadata("roles", "Test1", vec!["admin"].into());
        reflector.define_metadata("roles", "Test2", vec!["user"].into());
        reflector.define_metadata(
            "object",
            "Test1",
            ReflectorValue::object([("only1", "test1".into()), ("both", "overridden".into())]),
        );
        reflector.define_metadata(
            "object",
            "Test2",
            ReflectorValue::object([("only2", "test2".into()), ("both", "test".into())]),
        );

        assert_eq!(
            reflector.get_all("roles", &["Test1", "Test2"]),
            vec![
                Some(ReflectorValue::Array(vec!["admin".into()])),
                Some(ReflectorValue::Array(vec!["user".into()]))
            ]
        );
        assert_eq!(
            reflector.get_all_and_merge("roles", &["Test1", "Test2"]),
            ReflectorValue::Array(vec!["admin".into(), "user".into()])
        );
        assert_eq!(
            reflector.get_all_and_merge("object", &["Test1", "Test2"]),
            ReflectorValue::object([
                ("both", "test".into()),
                ("only1", "test1".into()),
                ("only2", "test2".into())
            ])
        );
        assert_eq!(
            reflector.get_all_and_override("roles", &["Test1", "Test2"]),
            Some(ReflectorValue::Array(vec!["admin".into()]))
        );
        assert_eq!(
            reflector.get_all_and_merge("missing", &["Test1"]),
            ReflectorValue::Array(Vec::new())
        );
    }
}
