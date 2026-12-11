use std::future::Future;

use crate::health_indicator::database::{DEFAULT_TIMEOUT_MS, DatabasePingCheckSettings};
use crate::health_indicator::{HealthIndicatorResult, HealthIndicatorService};
use crate::utils::{TimeoutError as PromiseTimeoutError, promiseTimeout};

pub type SequelizePingCheckSettings = DatabasePingCheckSettings;

pub trait SequelizeConnection {
    fn query_select_one(&self) -> impl Future<Output = Result<(), String>> + Send;
}

#[derive(Clone, Default)]
pub struct SequelizeHealthIndicator {
    pub healthIndicatorService: HealthIndicatorService,
}

impl SequelizeHealthIndicator {
    pub fn new() -> Self {
        Self {
            healthIndicatorService: HealthIndicatorService::new(),
        }
    }

    pub async fn pingCheck<C: SequelizeConnection>(
        &self,
        key: impl Into<String>,
        connection: Option<&C>,
        options: SequelizePingCheckSettings,
    ) -> HealthIndicatorResult {
        let check = self.healthIndicatorService.check(key);
        let timeout = options.timeout.unwrap_or(DEFAULT_TIMEOUT_MS);
        let Some(connection) = connection else {
            return check.down("Connection provider not found in application context");
        };

        match promiseTimeout(timeout, connection.query_select_one()).await {
            Ok(Ok(())) => check.up(()),
            Ok(Err(_)) => check.down(()),
            Err(PromiseTimeoutError) => check.down(format!("timeout of {timeout}ms exceeded")),
        }
    }
}
