//! Log-level enablement utility.

use crate::common::services::logger_service::LogLevel;

pub fn is_log_level_enabled(target_level: LogLevel, log_levels: Option<&[LogLevel]>) -> bool {
    let Some(log_levels) = log_levels.filter(|levels| !levels.is_empty()) else {
        return false;
    };
    if log_levels.contains(&target_level) {
        return true;
    }
    let highest = log_levels
        .iter()
        .map(|level| level.severity_value())
        .max()
        .unwrap_or(0);
    target_level.severity_value() >= highest
}
