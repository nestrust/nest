use crate::errors::STORAGE_EXCEEDED;
use crate::health_check::{HealthCheckError, HealthIndicatorResult};

pub type StorageExceededError = HealthCheckError;

pub fn storage_exceeded_error(keyword: &str, causes: HealthIndicatorResult) -> HealthCheckError {
    HealthCheckError::new(STORAGE_EXCEEDED(keyword), causes)
}
