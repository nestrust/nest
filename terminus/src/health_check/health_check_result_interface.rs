use crate::health_indicator::HealthIndicatorResult;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HealthCheckStatus {
    Error,
    Ok,
    ShuttingDown,
}

impl HealthCheckStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Ok => "ok",
            Self::ShuttingDown => "shutting_down",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HealthCheckResult {
    pub status: HealthCheckStatus,
    pub info: Option<HealthIndicatorResult>,
    pub error: Option<HealthIndicatorResult>,
    pub details: HealthIndicatorResult,
}
