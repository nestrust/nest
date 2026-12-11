use std::collections::BTreeMap;
pub fn MergeWithValues<K: Ord, V>(
    mut data: BTreeMap<K, V>,
    values: BTreeMap<K, V>,
) -> BTreeMap<K, V> {
    data.extend(values);
    data
}
