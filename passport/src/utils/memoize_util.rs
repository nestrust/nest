use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Arc, Mutex};

/// Rust equivalent of upstream `memoize.util.ts`.
pub fn memoize<K, V, F>(fn_: F) -> impl Fn(Option<K>) -> Arc<V> + Send + Sync
where
    K: Clone + Eq + Hash + From<&'static str> + Send + 'static,
    V: Send + Sync + 'static,
    F: Fn(Option<K>) -> V + Send + Sync + 'static,
{
    let cache = Mutex::new(HashMap::<K, Arc<V>>::new());
    move |arg: Option<K>| {
        let key = arg.clone().unwrap_or_else(|| K::from("default"));
        let mut cache = cache.lock().expect("memoize cache lock poisoned");
        if let Some(value) = cache.get(&key) {
            return Arc::clone(value);
        }
        let value = Arc::new(fn_(arg));
        cache.insert(key, Arc::clone(&value));
        value
    }
}
