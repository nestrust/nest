use crate::errors::UNHEALTHY_RESPONSE_CODE;
use crate::health_check::{HealthCheckError, HealthIndicatorResult};

pub type UnhealthyResponseCodeError = HealthCheckError;

pub fn unhealthy_response_code_error(
    responseCode: impl ToString,
    causes: HealthIndicatorResult,
) -> HealthCheckError {
    HealthCheckError::new(UNHEALTHY_RESPONSE_CODE(responseCode), causes)
}
