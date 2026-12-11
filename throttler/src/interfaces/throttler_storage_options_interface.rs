//! Port map for upstream `src/throttler-storage-options.interface.ts`.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThrottlerStorageOptions {
    pub totalHits: HashMap<String, u64>,
    pub expiresAt: u128,
    pub isBlocked: bool,
    pub blockExpiresAt: u128,
    pub hitExpirations: Vec<(String, u128)>,
}
