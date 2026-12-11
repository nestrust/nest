use thiserror::Error;

use crate::health_check::error_logger::ErrorLogger;
use crate::health_check::{
    HealthCheckExecutor, HealthCheckExecutorError, HealthCheckResult, HealthCheckStatus,
};
use crate::health_indicator::HealthIndicatorFunction;

#[derive(Debug, Error)]
pub enum HealthCheckServiceError {
    #[error("ServiceUnavailable")]
    ServiceUnavailable(HealthCheckResult),
    #[error("InternalServerError")]
    InternalServerError,
    #[error(transparent)]
    Executor(#[from] HealthCheckExecutorError),
}

pub trait LoggerService: Send + Sync {
    fn error(&self, message: &str);
}

#[derive(Default)]
pub struct ConsoleLogger;

impl LoggerService for ConsoleLogger {
    fn error(&self, message: &str) {
        eprintln!("{message}");
    }
}

pub struct HealthCheckService {
    pub healthCheckExecutor: HealthCheckExecutor,
    pub errorLogger: Box<dyn ErrorLogger>,
    pub logger: Box<dyn LoggerService>,
}

impl HealthCheckService {
    pub fn new(
        healthCheckExecutor: HealthCheckExecutor,
        errorLogger: Box<dyn ErrorLogger>,
        logger: Box<dyn LoggerService>,
    ) -> Self {
        Self {
            healthCheckExecutor,
            errorLogger,
            logger,
        }
    }

    pub async fn check(
        &self,
        healthIndicators: Vec<HealthIndicatorFunction>,
    ) -> Result<HealthCheckResult, HealthCheckServiceError> {
        let result = self.healthCheckExecutor.execute(healthIndicators).await?;

        match result.status {
            HealthCheckStatus::Ok => Ok(result),
            HealthCheckStatus::Error => {
                let msg = self
                    .errorLogger
                    .getErrorMessage("Health Check has failed!", &result.details);
                self.logger.error(&msg);
                Err(HealthCheckServiceError::ServiceUnavailable(result))
            }
            HealthCheckStatus::ShuttingDown => {
                Err(HealthCheckServiceError::ServiceUnavailable(result))
            }
        }
    }
}
