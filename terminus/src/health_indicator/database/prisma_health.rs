use std::future::Future;

use crate::health_indicator::database::{DEFAULT_TIMEOUT_MS, DatabasePingCheckSettings};
use crate::health_indicator::{HealthIndicatorResult, HealthIndicatorService};
use crate::utils::promiseTimeout;

pub type PrismaClientPingCheckSettings = DatabasePingCheckSettings;

pub trait PrismaClient {
    fn run_command_raw_ping(&self) -> impl Future<Output = Result<(), String>> + Send;
    fn query_raw_unsafe_select_one(&self) -> impl Future<Output = Result<(), String>> + Send;
}

#[derive(Clone, Default)]
pub struct PrismaHealthIndicator {
    pub healthIndicatorService: HealthIndicatorService,
}

impl PrismaHealthIndicator {
    pub fn new() -> Self {
        Self {
            healthIndicatorService: HealthIndicatorService::new(),
        }
    }

    async fn pingDb<C: PrismaClient>(&self, timeout: u64, prismaClient: &C) -> Result<(), String> {
        match promiseTimeout(timeout, prismaClient.run_command_raw_ping()).await {
            Ok(Ok(())) => Ok(()),
            Ok(Err(error)) if error.contains("Use the mongodb provider") => {
                promiseTimeout(timeout, prismaClient.query_raw_unsafe_select_one())
                    .await
                    .map_err(|_| format!("timeout of {timeout}ms exceeded"))?
            }
            Ok(Err(error)) => Err(error),
            Err(_) => Err(format!("timeout of {timeout}ms exceeded")),
        }
    }

    pub async fn pingCheck<C: PrismaClient>(
        &self,
        key: impl Into<String>,
        prismaClient: &C,
        options: PrismaClientPingCheckSettings,
    ) -> HealthIndicatorResult {
        let check = self.healthIndicatorService.check(key);
        let timeout = options.timeout.unwrap_or(DEFAULT_TIMEOUT_MS);

        match self.pingDb(timeout, prismaClient).await {
            Ok(()) => check.up(()),
            Err(message) if message == format!("timeout of {timeout}ms exceeded") => {
                check.down(message)
            }
            Err(_) => check.down(()),
        }
    }
}
