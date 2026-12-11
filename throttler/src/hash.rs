//! Port map for upstream `src/hash.ts`.

use sha2::{Digest, Sha256};

pub fn sha256(text: impl AsRef<[u8]>) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_ref());
    format!("{:x}", hasher.finalize())
}
