use std::sync::atomic::{AtomicBool, Ordering};

use futures_util::future::join_all;
use serde_json::{Map, Value};
use thiserror::Error;

use crate::health_check::{HealthCheckError, HealthCheckResult, HealthCheckStatus};
use crate::health_indicator::{HealthIndicatorFunction, HealthIndicatorResult};

#[derive(Debug, Error)]
pub enum HealthCheckExecutorError {
    #[error(transparent)]
    HealthCheck(#[from] HealthCheckError),
    #[error("{0}")]
    Unexpected(String),
}

pub type HealthCheckExecutorResult<T> = Result<T, HealthCheckExecutorError>;

#[derive(Default)]
pub struct HealthCheckExecutor {
    isShuttingDown: AtomicBool,
}

impl HealthCheckExecutor {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn execute(
        &self,
        healthIndicators: Vec<HealthIndicatorFunction>,
    ) -> HealthCheckExecutorResult<HealthCheckResult> {
        let (results, errors) = self.executeHealthIndicators(healthIndicators).await?;
        Ok(self.getResult(results, errors))
    }

    pub fn beforeApplicationShutdown(&self) {
        self.isShuttingDown.store(true, Ordering::SeqCst);
    }

    async fn executeHealthIndicators(
        &self,
        healthIndicators: Vec<HealthIndicatorFunction>,
    ) -> HealthCheckExecutorResult<(Vec<HealthIndicatorResult>, Vec<HealthIndicatorResult>)> {
        let mut results = Vec::new();
        let mut errors = Vec::new();

        let settled = join_all(healthIndicators.into_iter().map(|h| h())).await;
        for res in settled {
            match res {
                Ok(value) => {
                    for (key, value) in value {
                        match value.get("status").and_then(Value::as_str) {
                            Some("up") => results.push(single(key, value)),
                            Some("down") => errors.push(single(key, value)),
                            _ => {}
                        }
                    }
                }
                Err(HealthCheckExecutorError::HealthCheck(error)) => {
                    errors.push(error.causes);
                }
                Err(error) => return Err(error),
            }
        }

        Ok((results, errors))
    }

    fn getSummary(&self, results: Vec<HealthIndicatorResult>) -> HealthIndicatorResult {
        let mut summary = Map::new();
        for result in results {
            summary.extend(result);
        }
        summary
    }

    fn getResult(
        &self,
        results: Vec<HealthIndicatorResult>,
        errors: Vec<HealthIndicatorResult>,
    ) -> HealthCheckResult {
        let mut combined = results.clone();
        combined.extend(errors.clone());

        let info = self.getSummary(results);
        let error = self.getSummary(errors.clone());
        let details = self.getSummary(combined);

        let mut status = HealthCheckStatus::Ok;
        if !errors.is_empty() {
            status = HealthCheckStatus::Error;
        }
        if self.isShuttingDown.load(Ordering::SeqCst) {
            status = HealthCheckStatus::ShuttingDown;
        }

        HealthCheckResult {
            status,
            info: Some(info),
            error: Some(error),
            details,
        }
    }
}

fn single(key: String, value: Value) -> HealthIndicatorResult {
    let mut result = Map::new();
    result.insert(key, value);
    result
}
