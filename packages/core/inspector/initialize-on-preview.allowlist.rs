use std::any::TypeId;
use std::collections::HashSet;
use std::sync::{LazyLock, RwLock};
static ALLOWLIST: LazyLock<RwLock<HashSet<TypeId>>> = LazyLock::new(|| RwLock::new(HashSet::new()));
pub struct InitializeOnPreviewAllowlist;
impl InitializeOnPreviewAllowlist {
    pub fn add(typeId: TypeId) {
        ALLOWLIST.write().unwrap().insert(typeId);
    }
    pub fn has(typeId: TypeId) -> bool {
        ALLOWLIST.read().unwrap().contains(&typeId)
    }
}
