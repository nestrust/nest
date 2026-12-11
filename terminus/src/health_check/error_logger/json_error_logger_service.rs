use crate::health_check::error_logger::ErrorLogger;
use crate::health_indicator::HealthIndicatorResult;

#[derive(Default)]
pub struct JsonErrorLogger;

impl ErrorLogger for JsonErrorLogger {
    fn getErrorMessage(&self, message: &str, causes: &HealthIndicatorResult) -> String {
        serde_json::json!({ "message": message, "causes": causes }).to_string()
    }
}
