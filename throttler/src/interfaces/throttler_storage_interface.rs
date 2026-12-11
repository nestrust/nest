//! Port map for upstream `src/throttler-storage.interface.ts`.

use crate::interfaces::ThrottlerStorageRecord;

pub trait ThrottlerStorage {
    fn increment(
        &mut self,
        key: &str,
        ttl: u64,
        limit: u64,
        blockDuration: u64,
        throttlerName: &str,
    ) -> ThrottlerStorageRecord;
}
