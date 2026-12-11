//! Log-level filter parsing utility.

use crate::common::services::logger_service::{LOG_LEVELS, LogLevel};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseLogLevelsError {
    message: String,
}

impl ParseLogLevelsError {
    fn unknown_log_level(value: impl AsRef<str>) -> Self {
        Self {
            message: format!("parse error (unknown log level): {}", value.as_ref()),
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for ParseLogLevelsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.message())
    }
}

impl std::error::Error for ParseLogLevelsError {}

pub fn filter_log_levels(
    parseable_string: impl AsRef<str>,
) -> Result<Vec<LogLevel>, ParseLogLevelsError> {
    let sanitized = parseable_string.as_ref().replace(' ', "").to_lowercase();

    if let Some(rest) = sanitized.strip_prefix('>') {
        let (or_equal, level_name) = match rest.strip_prefix('=') {
            Some(level_name) => (true, level_name),
            None => (false, rest),
        };
        let log_level_index = LOG_LEVELS
            .iter()
            .position(|level| level.as_str() == level_name)
            .ok_or_else(|| ParseLogLevelsError::unknown_log_level(&sanitized))?;
        let start = if or_equal {
            log_level_index
        } else {
            log_level_index + 1
        };
        return Ok(LOG_LEVELS[start..].to_vec());
    }

    if sanitized.contains(',') {
        return Ok(sanitized
            .split(',')
            .filter_map(|value| value.parse::<LogLevel>().ok())
            .collect());
    }

    if let Ok(level) = sanitized.parse() {
        Ok(vec![level])
    } else {
        Ok(LOG_LEVELS.to_vec())
    }
}
