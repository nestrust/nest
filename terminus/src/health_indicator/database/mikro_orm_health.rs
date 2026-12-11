use std::future::Future;

use crate::health_indicator::database::{DEFAULT_TIMEOUT_MS, DatabasePingCheckSettings};
use crate::health_indicator::{HealthIndicatorResult, HealthIndicatorService};
use crate::utils::{TimeoutError as PromiseTimeoutError, promiseTimeout};

pub type MikroOrmPingCheckSettings = DatabasePingCheckSettings;

pub trait MikroOrmConnection {
    fn is_connected(&self) -> impl Future<Output = bool> + Send;
}

#[derive(Clone, Default)]
pub struct MikroOrmHealthIndicator {
    pub healthIndicatorService: HealthIndicatorService,
}

impl MikroOrmHealthIndicator {
    pub fn new() -> Self {
        Self {
            healthIndicatorService: HealthIndicatorService::new(),
        }
    }

    pub async fn pingCheck<C: MikroOrmConnection>(
        &self,
        key: impl Into<String>,
        connection: Option<&C>,
        options: MikroOrmPingCheckSettings,
    ) -> HealthIndicatorResult {
        let check = self.healthIndicatorService.check(key);
        let timeout = options.timeout.unwrap_or(DEFAULT_TIMEOUT_MS);
        let Some(connection) = connection else {
            return check.down(());
        };

        match promiseTimeout(timeout, connection.is_connected()).await {
            Ok(true) => check.up(()),
            Ok(false) => check.down("Not connected to database"),
            Err(PromiseTimeoutError) => check.down(format!("timeout of {timeout}ms exceeded")),
        }
    }
}
