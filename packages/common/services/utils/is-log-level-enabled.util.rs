use crate::services::LogLevel;
pub fn isLogLevelEnabled(target: LogLevel, levels: &[LogLevel]) -> bool {
    levels.contains(&target) || levels.iter().max().is_some_and(|max| target >= *max)
}
