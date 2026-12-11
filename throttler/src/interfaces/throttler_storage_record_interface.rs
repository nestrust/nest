//! Port map for upstream `src/throttler-storage-record.interface.ts`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThrottlerStorageRecord {
    pub totalHits: u64,
    pub timeToExpire: i64,
    pub isBlocked: bool,
    pub timeToBlockExpire: i64,
}
