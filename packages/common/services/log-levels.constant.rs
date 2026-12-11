#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Verbose,
    Debug,
    Log,
    Warn,
    Error,
    Fatal,
}
pub const LOG_LEVELS: [LogLevel; 6] = [
    LogLevel::Verbose,
    LogLevel::Debug,
    LogLevel::Log,
    LogLevel::Warn,
    LogLevel::Error,
    LogLevel::Fatal,
];
impl LogLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Verbose => "verbose",
            Self::Debug => "debug",
            Self::Log => "log",
            Self::Warn => "warn",
            Self::Error => "error",
            Self::Fatal => "fatal",
        }
    }
}
impl std::str::FromStr for LogLevel {
    type Err = String;
    fn from_str(value: &str) -> Result<Self, String> {
        LOG_LEVELS
            .into_iter()
            .find(|level| level.as_str() == value)
            .ok_or_else(|| format!("parse error (unknown log level): {value}"))
    }
}
