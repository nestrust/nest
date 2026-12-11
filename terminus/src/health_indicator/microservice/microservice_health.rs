use std::future::Future;

use crate::health_indicator::{HealthIndicatorResult, HealthIndicatorService};
use crate::utils::{TimeoutError as PromiseTimeoutError, promiseTimeout};

pub const TRANSPORT_KAFKA: i32 = 6;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MicroserviceHealthIndicatorOptions {
    pub transport: i32,
    pub timeout: Option<u64>,
    pub producerOnlyMode: bool,
}

pub trait MicroserviceClient {
    fn connect_and_close(
        &self,
        options: MicroserviceHealthIndicatorOptions,
    ) -> impl Future<Output = Result<(), String>> + Send;
}

#[derive(Clone, Default)]
pub struct MicroserviceHealthIndicator {
    pub healthIndicatorService: HealthIndicatorService,
}

impl MicroserviceHealthIndicator {
    pub fn new() -> Self {
        Self {
            healthIndicatorService: HealthIndicatorService::new(),
        }
    }

    pub async fn pingCheck<C: MicroserviceClient>(
        &self,
        key: impl Into<String>,
        client: &C,
        mut options: MicroserviceHealthIndicatorOptions,
    ) -> HealthIndicatorResult {
        let key = key.into();
        let check = self.healthIndicatorService.check(key.clone());
        let timeout = options.timeout.unwrap_or(1000);
        if options.transport == TRANSPORT_KAFKA {
            options.producerOnlyMode = true;
        }

        match promiseTimeout(timeout, client.connect_and_close(options)).await {
            Ok(Ok(())) => check.up(()),
            Ok(Err(message)) => check.down(message),
            Err(PromiseTimeoutError) => check.down(format!("timeout of {timeout}ms exceeded")),
        }
    }
}
