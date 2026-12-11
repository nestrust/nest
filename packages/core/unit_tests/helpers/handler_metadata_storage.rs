use crate::helpers::handler_metadata_storage::HandlerMetadataStorage;
use std::{any::TypeId, thread};
mod a {
    pub struct Controller;
}
mod b {
    pub struct Controller;
}
#[test]
fn separate_equal_class_names_and_methods() {
    let s = HandlerMetadataStorage::new();
    let a = TypeId::of::<a::Controller>();
    let b = TypeId::of::<b::Controller>();
    s.set(a, "get", 1);
    s.set(b, "get", 2);
    s.set(a, "post", 3);
    assert_eq!(*s.get(a, "get").unwrap(), 1);
    assert_eq!(*s.get(b, "get").unwrap(), 2);
    assert_eq!(*s.get(a, "post").unwrap(), 3);
    assert!(s.get(b, "post").is_none());
    s.set(a, "get", 9);
    assert_eq!(*s.get(a, "get").unwrap(), 9);
}
#[test]
fn multi_thread_access() {
    let s = HandlerMetadataStorage::new();
    let t = TypeId::of::<a::Controller>();
    thread::scope(|scope| {
        for i in 0..32 {
            let s = &s;
            scope.spawn(move || {
                s.set(t, format!("m{i}"), i);
                assert_eq!(*s.get(t, &format!("m{i}")).unwrap(), i);
            });
        }
    });
}

#[test]
fn removing_handler_metadata_does_not_invalidate_reader_snapshot() {
    let storage = HandlerMetadataStorage::new();
    let key = TypeId::of::<a::Controller>();
    storage.set(key, "read", 1);
    let original = storage.get(key, "read").unwrap();
    let removed = storage.remove(key, "read").unwrap();
    assert!(std::sync::Arc::ptr_eq(&original, &removed));
    assert!(storage.get(key, "read").is_none());
    storage.set(key, "read", 2);
    assert_eq!(*original, 1);
    assert_eq!(*storage.get(key, "read").unwrap(), 2);
}
