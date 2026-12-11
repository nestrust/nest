//! Source: nestjs-upstream/packages/core/metadata-scanner.ts.

use std::collections::{HashMap, HashSet};

use crate::core::metadata::PrototypeMetadata;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MetadataScanner {
    cached_methods: HashMap<String, Vec<String>>,
}

impl MetadataScanner {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_all_method_names(
        &mut self,
        cache_key: &str,
        prototype: &PrototypeMetadata,
    ) -> Vec<String> {
        if let Some(cached) = self.cached_methods.get(cache_key) {
            return cached.clone();
        }

        let mut visited = HashSet::new();
        let mut methods = Vec::new();
        for method in prototype.methods() {
            if !visited.insert(method.name.clone()) || !method.is_scannable() {
                continue;
            }
            methods.push(method.name.clone());
        }

        self.cached_methods
            .insert(cache_key.to_owned(), methods.clone());
        methods
    }

    pub fn scan_from_prototype<R>(
        &mut self,
        cache_key: &str,
        prototype: &PrototypeMetadata,
        callback: impl Fn(&str) -> Option<R>,
    ) -> Vec<R> {
        self.get_all_method_names(cache_key, prototype)
            .into_iter()
            .filter_map(|method| callback(&method))
            .collect()
    }
}
