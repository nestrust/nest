use crate::inspector::deterministic_uuid_registry::DeterministicUuidRegistry as Registry;
use std::{collections::HashSet, sync::Mutex, thread};
// One test owns the global clear operation for this file.
#[test]
fn deterministic_hash_collision_suffix_and_clear() {
    Registry::clear();
    assert_eq!(Registry::get("test", 0), "3556498");
    let a = Registry::get("hello", 0);
    assert_ne!(a, Registry::get("hello", 0));
    Registry::clear();
    assert_eq!(a, Registry::get("hello", 0));
    let ids = (0..20_000)
        .map(|_| Registry::get("same-string", 0))
        .collect::<HashSet<_>>();
    assert_eq!(ids.len(), 20_000);
    let first = (0..3).map(|_| Registry::get("seq", 0)).collect::<Vec<_>>();
    Registry::clear();
    assert_eq!(
        first,
        ["seq", "seq_1", "seq_2"].map(|s| Registry::get(s, 0))
    );
    let ids = Mutex::new(HashSet::new());
    thread::scope(|s| {
        for _ in 0..8 {
            let ids = &ids;
            s.spawn(move || {
                for _ in 0..1000 {
                    assert!(ids.lock().unwrap().insert(Registry::get("parallel", 0)));
                }
            });
        }
    });
    assert_eq!(ids.into_inner().unwrap().len(), 8000);
}
