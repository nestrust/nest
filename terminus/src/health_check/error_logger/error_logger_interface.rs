use crate::health_indicator::HealthIndicatorResult;

pub trait ErrorLogger: Send + Sync {
    fn getErrorMessage(&self, message: &str, causes: &HealthIndicatorResult) -> String;
}
