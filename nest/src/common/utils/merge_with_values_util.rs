//! Source: nestjs-upstream/packages/common/utils/merge-with-values.util.ts.

use serde_json::Value as JsonValue;
use std::any::type_name;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct MergedTypeMetadata {
    pub base_type_name: &'static str,
    pub generated_name: String,
    pub prototype_values: BTreeMap<String, JsonValue>,
}

pub fn merge_with_values<T: 'static>(
    data: impl IntoIterator<Item = (impl Into<String>, JsonValue)>,
) -> MergedTypeMetadata {
    let entries: Vec<(String, JsonValue)> = data
        .into_iter()
        .map(|(key, value)| (key.into(), value))
        .collect();
    let base_type_name = rust_constructor_name::<T>();
    let generated_name = format!("{base_type_name}{}", stringify_json_object(&entries));
    let prototype_values = entries.into_iter().collect();

    MergedTypeMetadata {
        base_type_name,
        generated_name,
        prototype_values,
    }
}

fn rust_constructor_name<T: 'static>() -> &'static str {
    type_name::<T>()
        .rsplit("::")
        .next()
        .unwrap_or(type_name::<T>())
}

fn stringify_json_object(entries: &[(String, JsonValue)]) -> String {
    let fields = entries
        .iter()
        .map(|(key, value)| {
            format!(
                "{}:{}",
                serde_json::to_string(key).expect("object keys are serializable"),
                value
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!("{{{fields}}}")
}
