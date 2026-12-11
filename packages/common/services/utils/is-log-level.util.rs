pub fn isLogLevel(value: &str) -> bool {
    value.parse::<crate::services::LogLevel>().is_ok()
}
