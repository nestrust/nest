use super::{filterLogLevels, isLogLevel};
use crate::services::LogLevel;
pub const LOG_LEVEL_ENV_VAR: &str = "NEST_LOG_LEVEL";
pub fn getEnvLogLevels() -> Option<Result<Vec<LogLevel>, String>> {
    let value = std::env::var(LOG_LEVEL_ENV_VAR)
        .ok()?
        .replace(' ', "")
        .to_ascii_lowercase();
    if value.is_empty() {
        return None;
    }
    if !value.starts_with('>') && !value.split(',').all(isLogLevel) {
        return Some(Err(format!("parse error (unknown log level): {value}")));
    }
    Some(filterLogLevels(&value))
}
