use futures_util::future::BoxFuture;
use serde_json::{Map, Value};

use crate::health_indicator::{HealthIndicatorResult, HealthIndicatorService};

pub type HealthIndicatorFunction = Box<
    dyn Fn() -> BoxFuture<
            'static,
            crate::health_check::HealthCheckExecutorResult<HealthIndicatorResult>,
        > + Send
        + Sync,
>;

#[derive(Clone, Default)]
pub struct HealthIndicator {
    service: HealthIndicatorService,
}

impl HealthIndicator {
    pub fn new() -> Self {
        Self {
            service: HealthIndicatorService::new(),
        }
    }

    pub fn getStatus(
        &self,
        key: impl Into<String>,
        isHealthy: bool,
        data: Option<Map<String, Value>>,
    ) -> HealthIndicatorResult {
        let session = self.service.check(key);
        match (isHealthy, data) {
            (true, Some(data)) => session.up(data),
            (true, None) => session.up(()),
            (false, Some(data)) => session.down(data),
            (false, None) => session.down(()),
        }
    }
}
