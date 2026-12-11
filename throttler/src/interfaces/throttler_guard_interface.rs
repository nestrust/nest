//! Port map for upstream `src/throttler.guard.interface.ts`.

use crate::interfaces::{ThrottlerOptions, ThrottlerStorageRecord};
use crate::throttler_guard::ExecutionContext;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThrottlerLimitDetail {
    pub totalHits: u64,
    pub timeToExpire: i64,
    pub isBlocked: bool,
    pub timeToBlockExpire: i64,
    pub ttl: u64,
    pub limit: u64,
    pub key: String,
    pub tracker: String,
}

impl ThrottlerLimitDetail {
    pub fn from_record(
        record: ThrottlerStorageRecord,
        ttl: u64,
        limit: u64,
        key: impl Into<String>,
        tracker: impl Into<String>,
    ) -> Self {
        Self {
            totalHits: record.totalHits,
            timeToExpire: record.timeToExpire,
            isBlocked: record.isBlocked,
            timeToBlockExpire: record.timeToBlockExpire,
            ttl,
            limit,
            key: key.into(),
            tracker: tracker.into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ThrottlerRequest {
    pub context: ExecutionContext,
    pub limit: u64,
    pub ttl: u64,
    pub throttler: ThrottlerOptions,
    pub blockDuration: u64,
}
