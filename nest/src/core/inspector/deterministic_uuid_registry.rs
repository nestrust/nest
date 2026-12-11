//! Source: nestjs-upstream/packages/core/inspector/deterministic-uuid-registry.ts.

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

static DETERMINISTIC_UUID_REGISTRY: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();

pub struct DeterministicUuidRegistry;

impl DeterministicUuidRegistry {
    pub fn get(str_value: impl AsRef<str>) -> String {
        Self::get_with_increment(str_value.as_ref(), 0)
    }

    pub fn clear() {
        registry()
            .lock()
            .expect("deterministic uuid registry mutex poisoned")
            .clear();
    }

    fn get_with_increment(str_value: &str, inc: u32) -> String {
        let source = if inc == 0 {
            str_value.to_owned()
        } else {
            format!("{str_value}_{inc}")
        };
        let id = Self::hash_code(&source);
        let mut registry = registry()
            .lock()
            .expect("deterministic uuid registry mutex poisoned");
        if registry.contains(&id) {
            drop(registry);
            return Self::get_with_increment(str_value, inc + 1);
        }
        registry.insert(id.clone());
        id
    }

    fn hash_code(value: &str) -> String {
        let mut hash = 0_i32;
        for code_unit in value.encode_utf16() {
            hash = hash.wrapping_mul(31).wrapping_add(i32::from(code_unit));
        }
        hash.to_string()
    }
}

fn registry() -> &'static Mutex<HashSet<String>> {
    DETERMINISTIC_UUID_REGISTRY.get_or_init(|| Mutex::new(HashSet::new()))
}
