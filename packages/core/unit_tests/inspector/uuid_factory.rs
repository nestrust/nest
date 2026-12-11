use crate::inspector::uuid_factory::UuidFactory;
use std::{collections::HashSet, sync::Mutex, thread};
#[test]
fn random_native_identifiers_unique_concurrently() {
    let ids = Mutex::new(HashSet::new());
    thread::scope(|s| {
        for _ in 0..8 {
            let ids = &ids;
            s.spawn(move || {
                for _ in 0..200 {
                    assert!(ids.lock().unwrap().insert(UuidFactory::random_id()));
                }
            });
        }
    });
    assert_eq!(ids.into_inner().unwrap().len(), 1600);
}
