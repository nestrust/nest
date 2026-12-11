//! Source: nestjs-upstream/packages/common/utils/random-string-generator.util.ts.

use sha2::{Digest, Sha256};
use std::any::type_name;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static RANDOM_STRING_COUNTER: AtomicU64 = AtomicU64::new(0);

pub fn random_string_generator() -> String {
    const UID_ALPHABET: &[u8; 64] =
        b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ_abcdefghijklmnopqrstuvwxyz-";
    let counter = RANDOM_STRING_COUNTER.fetch_add(1, Ordering::Relaxed);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let mut seed = Sha256::new();
    seed.update(now.to_le_bytes());
    seed.update(counter.to_le_bytes());
    seed.update(type_name::<AtomicU64>().as_bytes());
    let digest = seed.finalize();

    digest
        .iter()
        .take(21)
        .map(|byte| UID_ALPHABET[(byte & 0b0011_1111) as usize] as char)
        .collect()
}
