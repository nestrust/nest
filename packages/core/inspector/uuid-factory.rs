use super::deterministic_uuid_registry::DeterministicUuidRegistry;
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::sync::{
    LazyLock,
    atomic::{AtomicU8, AtomicU64, Ordering},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UuidFactoryMode {
    Random,
    Deterministic,
}
static MODE: AtomicU8 = AtomicU8::new(0);
static SEQ: AtomicU64 = AtomicU64::new(0);
static SEED: LazyLock<RandomState> = LazyLock::new(RandomState::new);
pub struct UuidFactory;
impl UuidFactory {
    pub fn set_mode(value: UuidFactoryMode) {
        MODE.store(
            if value == UuidFactoryMode::Random {
                0
            } else {
                1
            },
            Ordering::Release,
        );
    }
    pub fn get(key: &str) -> String {
        if MODE.load(Ordering::Acquire) == 1 {
            DeterministicUuidRegistry::get(key, 0)
        } else {
            Self::random_id()
        }
    }
    // Non-cryptographic identifier. Do not use for security tokens.
    pub(crate) fn random_id() -> String {
        let n = SEQ
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .expect("identifier counter exhausted");
        format!("{:016x}{:016x}", SEED.hash_one(n), n)
    }
}
