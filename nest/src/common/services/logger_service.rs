//! Core logger service contracts and static logger.

use super::console_logger_service::{ConsoleLogger, LogRecord};
use std::fmt;
use std::str::FromStr;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

pub const LOG_LEVELS: [LogLevel; 6] = [
    LogLevel::Verbose,
    LogLevel::Debug,
    LogLevel::Log,
    LogLevel::Warn,
    LogLevel::Error,
    LogLevel::Fatal,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LogLevel {
    Verbose,
    Debug,
    Log,
    Warn,
    Error,
    Fatal,
}

impl LogLevel {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Verbose => "verbose",
            Self::Debug => "debug",
            Self::Log => "log",
            Self::Warn => "warn",
            Self::Error => "error",
            Self::Fatal => "fatal",
        }
    }

    pub(crate) const fn severity_value(self) -> u8 {
        match self {
            Self::Verbose => 0,
            Self::Debug => 1,
            Self::Log => 2,
            Self::Warn => 3,
            Self::Error => 4,
            Self::Fatal => 5,
        }
    }
}

impl fmt::Display for LogLevel {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for LogLevel {
    type Err = ParseLogLevelError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "verbose" => Ok(Self::Verbose),
            "debug" => Ok(Self::Debug),
            "log" => Ok(Self::Log),
            "warn" => Ok(Self::Warn),
            "error" => Ok(Self::Error),
            "fatal" => Ok(Self::Fatal),
            _ => Err(ParseLogLevelError::new(value)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseLogLevelError {
    value: String,
}

impl ParseLogLevelError {
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
        }
    }

    pub fn value(&self) -> &str {
        &self.value
    }
}

impl fmt::Display for ParseLogLevelError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "unknown log level: {}", self.value)
    }
}

impl std::error::Error for ParseLogLevelError {}

pub trait LoggerService: Send + Sync {
    fn log(&self, message: impl Into<String>, optional_params: &[&str]);
    fn error(&self, message: impl Into<String>, optional_params: &[&str]);
    fn warn(&self, message: impl Into<String>, optional_params: &[&str]);
    fn debug(&self, message: impl Into<String>, optional_params: &[&str]);
    fn verbose(&self, message: impl Into<String>, optional_params: &[&str]);
    fn fatal(&self, message: impl Into<String>, optional_params: &[&str]);
    fn set_log_levels(&self, levels: Vec<LogLevel>);
}

#[derive(Debug)]
struct LoggerState {
    static_instance_ref: Option<Arc<ConsoleLogger>>,
    log_levels: Vec<LogLevel>,
    buffer: Vec<LogRecord>,
    is_buffer_attached: bool,
}

impl Default for LoggerState {
    fn default() -> Self {
        Self {
            static_instance_ref: Some(Arc::new(ConsoleLogger::new())),
            log_levels: Vec::new(),
            buffer: Vec::new(),
            is_buffer_attached: false,
        }
    }
}

fn logger_state() -> &'static Mutex<LoggerState> {
    static LOGGER_STATE: OnceLock<Mutex<LoggerState>> = OnceLock::new();
    LOGGER_STATE.get_or_init(|| Mutex::new(LoggerState::default()))
}

#[derive(Debug, Clone, Default)]
pub struct Logger {
    context: Option<String>,
}

impl Logger {
    pub fn new() -> Self {
        Self { context: None }
    }

    pub fn with_context(context: impl Into<String>) -> Self {
        Self {
            context: Some(context.into()),
        }
    }

    pub fn log(&self, message: impl Into<String>, optional_params: &[&str]) {
        self.dispatch(LogLevel::Log, message.into(), optional_params);
    }

    pub fn error(&self, message: impl Into<String>, optional_params: &[&str]) {
        self.dispatch(LogLevel::Error, message.into(), optional_params);
    }

    pub fn warn(&self, message: impl Into<String>, optional_params: &[&str]) {
        self.dispatch(LogLevel::Warn, message.into(), optional_params);
    }

    pub fn debug(&self, message: impl Into<String>, optional_params: &[&str]) {
        self.dispatch(LogLevel::Debug, message.into(), optional_params);
    }

    pub fn verbose(&self, message: impl Into<String>, optional_params: &[&str]) {
        self.dispatch(LogLevel::Verbose, message.into(), optional_params);
    }

    pub fn fatal(&self, message: impl Into<String>, optional_params: &[&str]) {
        self.dispatch(LogLevel::Fatal, message.into(), optional_params);
    }

    pub fn override_logger(logger: Option<Arc<ConsoleLogger>>) {
        logger_state()
            .lock()
            .expect("logger mutex poisoned")
            .static_instance_ref = logger;
    }

    pub fn override_log_levels(levels: Vec<LogLevel>) {
        let mut state = logger_state().lock().expect("logger mutex poisoned");
        state.log_levels = levels.clone();
        if let Some(logger) = &state.static_instance_ref {
            logger.set_log_levels(levels);
        }
    }

    pub fn is_level_enabled(level: LogLevel) -> bool {
        let state = logger_state().lock().expect("logger mutex poisoned");
        state
            .static_instance_ref
            .as_ref()
            .is_some_and(|logger| logger.is_level_enabled(level))
    }

    pub fn attach_buffer() {
        logger_state()
            .lock()
            .expect("logger mutex poisoned")
            .is_buffer_attached = true;
    }

    pub fn detach_buffer() {
        logger_state()
            .lock()
            .expect("logger mutex poisoned")
            .is_buffer_attached = false;
    }

    pub fn flush() {
        let mut state = logger_state().lock().expect("logger mutex poisoned");
        let logger = state.static_instance_ref.clone();
        let records: Vec<_> = state.buffer.drain(..).collect();
        drop(state);
        if let Some(logger) = logger {
            for record in records {
                logger.append(record.level, record.message, &[]);
            }
        }
    }

    pub fn get_timestamp() -> String {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_millis().to_string())
            .unwrap_or_else(|_| "0".to_owned())
    }

    fn dispatch(&self, level: LogLevel, message: String, optional_params: &[&str]) {
        let state = logger_state().lock().expect("logger mutex poisoned");
        if state.is_buffer_attached {
            drop(state);
            logger_state()
                .lock()
                .expect("logger mutex poisoned")
                .buffer
                .push(LogRecord {
                    level,
                    message,
                    context: self.context.clone(),
                    stack: optional_params.first().map(|value| (*value).to_owned()),
                    timestamp_ms: SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|duration| duration.as_millis())
                        .unwrap_or_default(),
                });
            return;
        }
        if let Some(logger) = &state.static_instance_ref {
            if let Some(context) = &self.context {
                logger.set_context(context.clone());
            }
            logger.append(level, message, optional_params);
            logger.reset_context();
        }
    }
}
