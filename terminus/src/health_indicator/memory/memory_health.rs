use sysinfo::System;

use crate::errors::STORAGE_EXCEEDED;
use crate::health_indicator::{HealthIndicatorResult, HealthIndicatorService};

#[derive(Clone, Default)]
pub struct MemoryHealthIndicator {
    pub healthIndicatorService: HealthIndicatorService,
}

impl MemoryHealthIndicator {
    pub fn new() -> Self {
        Self {
            healthIndicatorService: HealthIndicatorService::new(),
        }
    }

    pub async fn checkHeap(
        &self,
        key: impl Into<String>,
        heapUsedThreshold: u64,
    ) -> HealthIndicatorResult {
        let check = self.healthIndicatorService.check(key);
        let heapUsed = current_memory_bytes();
        if heapUsedThreshold < heapUsed {
            check.down(STORAGE_EXCEEDED("heap"))
        } else {
            check.up(())
        }
    }

    pub async fn checkRSS(
        &self,
        key: impl Into<String>,
        rssThreshold: u64,
    ) -> HealthIndicatorResult {
        let check = self.healthIndicatorService.check(key);
        let rss = current_memory_bytes();
        if rssThreshold < rss {
            check.down(STORAGE_EXCEEDED("rss"))
        } else {
            check.up(())
        }
    }
}

fn current_memory_bytes() -> u64 {
    let mut system = System::new_all();
    system.refresh_all();
    sysinfo::get_current_pid()
        .ok()
        .and_then(|pid| system.process(pid).map(|p| p.memory()))
        .unwrap_or(0)
}
