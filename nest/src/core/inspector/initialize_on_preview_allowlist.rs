//! Source: nestjs-upstream/packages/core/inspector/initialize-on-preview.allowlist.ts.

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

use crate::core::metadata::InjectionToken;

static PREVIEW_ALLOWLIST: OnceLock<Mutex<HashSet<InjectionToken>>> = OnceLock::new();

pub struct InitializeOnPreviewAllowlist;

impl InitializeOnPreviewAllowlist {
    pub fn add(token: InjectionToken) {
        PREVIEW_ALLOWLIST
            .get_or_init(|| Mutex::new(HashSet::new()))
            .lock()
            .expect("preview allowlist mutex poisoned")
            .insert(token);
    }

    pub fn has(token: &InjectionToken) -> bool {
        PREVIEW_ALLOWLIST
            .get_or_init(|| Mutex::new(HashSet::new()))
            .lock()
            .expect("preview allowlist mutex poisoned")
            .contains(token)
    }

    pub fn clear() {
        PREVIEW_ALLOWLIST
            .get_or_init(|| Mutex::new(HashSet::new()))
            .lock()
            .expect("preview allowlist mutex poisoned")
            .clear();
    }
}
