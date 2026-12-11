//! Source: nestjs-upstream/packages/common/utils/extend-metadata.util.ts.

use std::collections::BTreeMap;

pub fn extend_array_metadata<T: Clone>(previous_value: Option<&[T]>, metadata: &[T]) -> Vec<T> {
    let mut value = previous_value.map_or_else(Vec::new, ToOwned::to_owned);
    value.extend_from_slice(metadata);
    value
}

pub fn extend_array_metadata_for_target<T: Clone>(
    target: &mut BTreeMap<String, Vec<T>>,
    key: impl Into<String>,
    metadata: &[T],
) {
    target
        .entry(key.into())
        .or_default()
        .extend_from_slice(metadata);
}
