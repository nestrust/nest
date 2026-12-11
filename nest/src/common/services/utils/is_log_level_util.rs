//! Log-level predicate utility.

use crate::common::services::logger_service::LOG_LEVELS;

pub fn is_log_level(maybe_log_level: impl AsRef<str>) -> bool {
    LOG_LEVELS
        .iter()
        .any(|level| level.as_str() == maybe_log_level.as_ref())
}
