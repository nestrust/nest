use crate::errors::TIMEOUT_EXCEEDED;
use crate::health_check::{HealthCheckError, HealthIndicatorResult};

pub type TimeoutError = HealthCheckError;

pub fn timeout_error(timeout: u64, causes: HealthIndicatorResult) -> HealthCheckError {
    HealthCheckError::new(TIMEOUT_EXCEEDED(timeout), causes)
}
