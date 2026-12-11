use crate::health_indicator::database::{DEFAULT_TIMEOUT_MS, DatabasePingCheckSettings};
use crate::health_indicator::{HealthIndicatorResult, HealthIndicatorService};
use crate::utils::{TimeoutError as PromiseTimeoutError, promiseTimeout};

pub type MongoosePingCheckSettings = DatabasePingCheckSettings;

pub trait MongooseConnection {
    fn ready_state(&self) -> i32;
}

#[derive(Clone, Default)]
pub struct MongooseHealthIndicator {
    pub healthIndicatorService: HealthIndicatorService,
}

impl MongooseHealthIndicator {
    pub fn new() -> Self {
        Self {
            healthIndicatorService: HealthIndicatorService::new(),
        }
    }

    pub async fn pingCheck<C: MongooseConnection>(
        &self,
        key: impl Into<String>,
        connection: Option<&C>,
        options: MongoosePingCheckSettings,
    ) -> HealthIndicatorResult {
        let check = self.healthIndicatorService.check(key);
        let timeout = options.timeout.unwrap_or(DEFAULT_TIMEOUT_MS);
        let Some(connection) = connection else {
            return check.down("Connection provider not found in application context");
        };

        let ping = async {
            if connection.ready_state() == 1 {
                Ok(())
            } else {
                Err(())
            }
        };
        match promiseTimeout(timeout, ping).await {
            Ok(Ok(())) => check.up(()),
            Ok(Err(())) => check.down(()),
            Err(PromiseTimeoutError) => check.down(format!("timeout of {timeout}ms exceeded")),
        }
    }
}
