use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex};
#[derive(Default)]
struct Registry {
    used: HashSet<String>,
    nextIncrements: HashMap<String, u64>,
}
static REGISTRY: LazyLock<Mutex<Registry>> = LazyLock::new(|| Mutex::new(Registry::default()));
pub struct DeterministicUuidRegistry;
impl DeterministicUuidRegistry {
    pub fn get(s: &str, inc: u64) -> String {
        let mut registry = REGISTRY.lock().unwrap();
        let mut inc = inc.max(*registry.nextIncrements.get(s).unwrap_or(&0));
        loop {
            let id = if inc == 0 {
                Self::hashCode(s)
            } else {
                Self::hashCode(&format!("{s}_{inc}"))
            };
            if registry.used.insert(id.clone()) {
                registry.nextIncrements.insert(
                    s.to_owned(),
                    inc.checked_add(1).expect("identifier counter exhausted"),
                );
                return id;
            }
            inc = inc.checked_add(1).expect("identifier counter exhausted");
        }
    }
    pub fn clear() {
        *REGISTRY.lock().unwrap() = Registry::default();
    }
    pub(super) fn hashCode(s: &str) -> String {
        // JS hashes UTF-16 code units and truncates to a signed 32-bit integer.
        s.encode_utf16()
            .fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(i32::from(c)))
            .to_string()
    }
}
