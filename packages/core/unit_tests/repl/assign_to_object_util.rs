use crate::repl::assign_to_object_util::assignToObject;
use std::{collections::BTreeMap, sync::Arc};
#[test]
fn copy_keeps_values_and_replaces_duplicates() {
    let shared = Arc::new(7);
    let mut target = BTreeMap::from([("old", Arc::new(1)), ("same", Arc::new(2))]);
    let source = BTreeMap::from([("same", shared.clone()), ("new", Arc::new(3))]);
    assignToObject(&mut target, &source);
    assert_eq!(target.len(), 3);
    assert!(Arc::ptr_eq(&target["same"], &shared));
}
