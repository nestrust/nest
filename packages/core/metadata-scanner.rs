use std::collections::{HashMap, HashSet};
use std::sync::{Arc, RwLock, Weak};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PropertyKind {
    Method,
    Getter,
    Setter,
    Value,
}
#[derive(Clone, Debug)]
pub struct PropertyDescriptor {
    pub name: String,
    pub kind: PropertyKind,
}
/// Rust has no prototype reflection. An immutable description is supplied by
/// the caller (later by macros). Different objects always have different keys.
#[derive(Clone, Debug)]
pub struct Prototype {
    pub properties: Vec<PropertyDescriptor>,
    pub parent: Option<Arc<Prototype>>,
}
type CacheEntry = (Weak<Prototype>, Arc<Vec<String>>);
#[derive(Default)]
pub struct MetadataScanner {
    cachedScannedPrototypes: RwLock<HashMap<usize, CacheEntry>>,
}
impl MetadataScanner {
    pub fn new() -> Self {
        Self::default()
    }
    /// Remove cache records whose prototype has been dropped. Cached method lists
    /// remain alive for callers holding their Arc snapshots.
    pub fn pruneCache(&self) -> usize {
        let mut cache = self.cachedScannedPrototypes.write().unwrap();
        let before = cache.len();
        cache.retain(|_, (weak, _)| weak.strong_count() != 0);
        before - cache.len()
    }
    pub fn scanFromPrototype<R>(
        &self,
        prototype: Option<&Arc<Prototype>>,
        mut callback: impl FnMut(&str) -> Option<R>,
    ) -> Vec<R> {
        self.getAllMethodNames(prototype)
            .iter()
            .filter_map(|name| callback(name))
            .collect()
    }
    pub fn getAllFilteredMethodNames(
        &self,
        prototype: &Arc<Prototype>,
    ) -> impl Iterator<Item = String> {
        self.getAllMethodNames(Some(prototype))
            .as_ref()
            .clone()
            .into_iter()
    }
    pub fn getAllMethodNames(&self, prototype: Option<&Arc<Prototype>>) -> Arc<Vec<String>> {
        let Some(prototype) = prototype else {
            return Arc::new(Vec::new());
        };
        let key = Arc::as_ptr(prototype) as usize;
        if let Some((weak, value)) = self.cachedScannedPrototypes.read().unwrap().get(&key)
            && weak.upgrade().is_some_and(|p| Arc::ptr_eq(&p, prototype))
        {
            return value.clone();
        }
        let result = Arc::new(Self::scan(Some(prototype)));
        let mut cache = self.cachedScannedPrototypes.write().unwrap();
        cache.retain(|_, (weak, _)| weak.strong_count() != 0);
        if let Some((weak, value)) = cache.get(&key)
            && weak.upgrade().is_some_and(|p| Arc::ptr_eq(&p, prototype))
        {
            return value.clone();
        }
        cache.insert(key, (Arc::downgrade(prototype), result.clone()));
        result
    }
    fn scan(prototype: Option<&Arc<Prototype>>) -> Vec<String> {
        let mut result = Vec::new();
        let mut names = HashSet::new();
        let mut current = prototype.map(Arc::as_ref);
        while let Some(p) = current {
            for property in &p.properties {
                if !names.insert(property.name.clone()) {
                    continue;
                }
                if property.name != "constructor" && property.kind == PropertyKind::Method {
                    result.push(property.name.clone());
                }
            }
            current = p.parent.as_deref();
        }
        result
    }
}
