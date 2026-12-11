//! Source: nestjs-upstream/packages/core/inspector/uuid-factory.ts.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use super::DeterministicUuidRegistry;

static UUID_FACTORY_MODE: OnceLock<Mutex<UuidFactoryMode>> = OnceLock::new();
static RANDOM_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UuidFactoryMode {
    Random,
    Deterministic,
}

pub struct UuidFactory;

impl UuidFactory {
    pub fn set_mode(value: UuidFactoryMode) {
        *UUID_FACTORY_MODE
            .get_or_init(|| Mutex::new(UuidFactoryMode::Random))
            .lock()
            .expect("uuid factory mode mutex poisoned") = value;
    }

    pub fn mode() -> UuidFactoryMode {
        *UUID_FACTORY_MODE
            .get_or_init(|| Mutex::new(UuidFactoryMode::Random))
            .lock()
            .expect("uuid factory mode mutex poisoned")
    }

    pub fn get(key: impl AsRef<str>) -> String {
        match Self::mode() {
            UuidFactoryMode::Deterministic => DeterministicUuidRegistry::get(key.as_ref()),
            UuidFactoryMode::Random => random_string_generator(),
        }
    }
}

fn random_string_generator() -> String {
    let counter = RANDOM_COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    format!("{:x}{:x}", nanos, counter)
}
