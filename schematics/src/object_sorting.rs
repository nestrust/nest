use std::collections::BTreeMap;

pub fn sort_object_by_keys<T>(
    object: impl IntoIterator<Item = (String, T)>,
) -> BTreeMap<String, T> {
    object.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_object_entries_by_key() {
        let sorted = sort_object_by_keys([
            ("zebra".to_string(), 1),
            ("alpha".to_string(), 2),
            ("module".to_string(), 3),
        ]);
        let keys = sorted.keys().cloned().collect::<Vec<_>>();
        assert_eq!(keys, vec!["alpha", "module", "zebra"]);
    }
}
