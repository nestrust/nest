use crate::errors::CONNECTION_NOT_FOUND;
use crate::health_check::{HealthCheckError, HealthIndicatorResult};

pub type ConnectionNotFoundError = HealthCheckError;

pub fn connection_not_found_error(causes: HealthIndicatorResult) -> HealthCheckError {
    HealthCheckError::new(CONNECTION_NOT_FOUND, causes)
}
