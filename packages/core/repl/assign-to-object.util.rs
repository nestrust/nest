use std::collections::BTreeMap;
/// Native scope descriptors retain their enum payload and Arc-backed values.
pub fn assignToObject<K: Ord + Clone, V: Clone>(
    target: &mut BTreeMap<K, V>,
    source: &BTreeMap<K, V>,
) {
    target.extend(source.iter().map(|(k, v)| (k.clone(), v.clone())));
}
