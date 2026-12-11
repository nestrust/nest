use crate::health_indicator::HealthIndicatorResult;
use thiserror::Error;

#[derive(Clone, Debug, Error, PartialEq)]
#[error("{message}")]
pub struct HealthCheckError {
    pub message: String,
    pub causes: HealthIndicatorResult,
}

impl HealthCheckError {
    pub fn new(message: impl Into<String>, causes: HealthIndicatorResult) -> Self {
        Self {
            message: message.into(),
            causes,
        }
    }
}
