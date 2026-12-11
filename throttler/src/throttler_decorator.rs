//! Port map for upstream `src/throttler.decorator.ts`.

use std::collections::HashMap;

use crate::throttler_constants::{
    THROTTLER_BLOCK_DURATION, THROTTLER_KEY_GENERATOR, THROTTLER_LIMIT, THROTTLER_SKIP,
    THROTTLER_TRACKER, THROTTLER_TTL,
};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ThrottlerMethodOrControllerOptions {
    pub limit: Option<u64>,
    pub ttl: Option<u64>,
    pub blockDuration: Option<u64>,
    pub getTracker: Option<String>,
    pub generateKey: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ThrottlerMetadata {
    pub limits: HashMap<String, u64>,
    pub ttls: HashMap<String, u64>,
    pub blockDurations: HashMap<String, u64>,
    pub trackers: HashMap<String, String>,
    pub keyGenerators: HashMap<String, String>,
    pub skips: HashMap<String, bool>,
}

impl ThrottlerMetadata {
    pub fn single(name: impl Into<String>, limit: u64, ttl: Option<u64>) -> Self {
        let name = name.into();
        let mut metadata = Self::default();
        metadata.limits.insert(name.clone(), limit);
        if let Some(ttl) = ttl {
            metadata.ttls.insert(name, ttl);
        }
        metadata
    }

    pub fn constants(&self) -> [&'static str; 6] {
        [
            THROTTLER_TTL,
            THROTTLER_LIMIT,
            THROTTLER_BLOCK_DURATION,
            THROTTLER_TRACKER,
            THROTTLER_KEY_GENERATOR,
            THROTTLER_SKIP,
        ]
    }

    pub fn merge_override(handler: Option<&Self>, classRef: Option<&Self>) -> Self {
        let mut merged = classRef.cloned().unwrap_or_default();
        if let Some(handler) = handler {
            merged.limits.extend(handler.limits.clone());
            merged.ttls.extend(handler.ttls.clone());
            merged.blockDurations.extend(handler.blockDurations.clone());
            merged.trackers.extend(handler.trackers.clone());
            merged.keyGenerators.extend(handler.keyGenerators.clone());
            merged.skips.extend(handler.skips.clone());
        }
        merged
    }
}

pub fn Throttle(options: HashMap<String, ThrottlerMethodOrControllerOptions>) -> ThrottlerMetadata {
    let mut metadata = ThrottlerMetadata::default();
    for (name, option) in options {
        if let Some(ttl) = option.ttl {
            metadata.ttls.insert(name.clone(), ttl);
        }
        if let Some(limit) = option.limit {
            metadata.limits.insert(name.clone(), limit);
        }
        if let Some(blockDuration) = option.blockDuration {
            metadata.blockDurations.insert(name.clone(), blockDuration);
        }
        if let Some(getTracker) = option.getTracker {
            metadata.trackers.insert(name.clone(), getTracker);
        }
        if let Some(generateKey) = option.generateKey {
            metadata.keyGenerators.insert(name, generateKey);
        }
    }
    metadata
}

pub fn SkipThrottle(skip: Option<HashMap<String, bool>>) -> ThrottlerMetadata {
    let mut metadata = ThrottlerMetadata::default();
    metadata.skips = skip.unwrap_or_else(|| HashMap::from([("default".to_string(), true)]));
    metadata
}

pub fn InjectThrottlerOptions() -> &'static str {
    crate::throttler_providers::getOptionsToken()
}

pub fn InjectThrottlerStorage() -> &'static str {
    crate::throttler_providers::getStorageToken()
}
