//! Console logger implementation.

use super::logger_service::{LogLevel, LoggerService};
use super::utils::is_log_level_enabled;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogRecord {
    pub level: LogLevel,
    pub message: String,
    pub context: Option<String>,
    pub stack: Option<String>,
    pub timestamp_ms: u128,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsoleLoggerOptions {
    pub log_levels: Vec<LogLevel>,
    pub timestamp: bool,
    pub prefix: String,
    pub json: bool,
    pub colors: bool,
    pub context: Option<String>,
    pub force_console: bool,
    pub compact: bool,
}

impl Default for ConsoleLoggerOptions {
    fn default() -> Self {
        Self {
            log_levels: vec![
                LogLevel::Log,
                LogLevel::Error,
                LogLevel::Warn,
                LogLevel::Debug,
                LogLevel::Verbose,
                LogLevel::Fatal,
            ],
            timestamp: false,
            prefix: "Nest".to_owned(),
            json: false,
            colors: false,
            context: None,
            force_console: false,
            compact: false,
        }
    }
}

#[derive(Debug, Default)]
struct ConsoleLoggerState {
    options: ConsoleLoggerOptions,
    original_context: Option<String>,
    records: Vec<LogRecord>,
}

#[derive(Debug, Default)]
pub struct ConsoleLogger {
    state: Mutex<ConsoleLoggerState>,
}

impl ConsoleLogger {
    pub fn new() -> Self {
        Self::with_options(ConsoleLoggerOptions::default())
    }

    pub fn with_context(context: impl Into<String>) -> Self {
        let context = context.into();
        let options = ConsoleLoggerOptions {
            context: Some(context.clone()),
            ..ConsoleLoggerOptions::default()
        };
        Self {
            state: Mutex::new(ConsoleLoggerState {
                options,
                original_context: Some(context),
                records: Vec::new(),
            }),
        }
    }

    pub fn with_options(options: ConsoleLoggerOptions) -> Self {
        let original_context = options.context.clone();
        Self {
            state: Mutex::new(ConsoleLoggerState {
                options,
                original_context,
                records: Vec::new(),
            }),
        }
    }

    pub fn set_context(&self, context: impl Into<String>) {
        self.state
            .lock()
            .expect("logger mutex poisoned")
            .options
            .context = Some(context.into());
    }

    pub fn reset_context(&self) {
        let mut state = self.state.lock().expect("logger mutex poisoned");
        state.options.context = state.original_context.clone();
    }

    pub fn is_level_enabled(&self, level: LogLevel) -> bool {
        let state = self.state.lock().expect("logger mutex poisoned");
        is_log_level_enabled(level, Some(&state.options.log_levels))
    }

    pub fn records(&self) -> Vec<LogRecord> {
        self.state
            .lock()
            .expect("logger mutex poisoned")
            .records
            .clone()
    }

    pub(crate) fn append(&self, level: LogLevel, message: String, optional_params: &[&str]) {
        if !self.is_level_enabled(level) {
            return;
        }
        let stack = if level == LogLevel::Error {
            optional_params.first().map(|value| (*value).to_owned())
        } else {
            None
        };
        let mut state = self.state.lock().expect("logger mutex poisoned");
        let context = if level == LogLevel::Error {
            optional_params
                .get(1)
                .map(|value| (*value).to_owned())
                .or_else(|| state.options.context.clone())
        } else {
            state.options.context.clone()
        };
        let timestamp_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_millis())
            .unwrap_or_default();
        state.records.push(LogRecord {
            level,
            message,
            context,
            stack,
            timestamp_ms,
        });
    }
}

impl LoggerService for ConsoleLogger {
    fn log(&self, message: impl Into<String>, optional_params: &[&str]) {
        self.append(LogLevel::Log, message.into(), optional_params);
    }

    fn error(&self, message: impl Into<String>, optional_params: &[&str]) {
        self.append(LogLevel::Error, message.into(), optional_params);
    }

    fn warn(&self, message: impl Into<String>, optional_params: &[&str]) {
        self.append(LogLevel::Warn, message.into(), optional_params);
    }

    fn debug(&self, message: impl Into<String>, optional_params: &[&str]) {
        self.append(LogLevel::Debug, message.into(), optional_params);
    }

    fn verbose(&self, message: impl Into<String>, optional_params: &[&str]) {
        self.append(LogLevel::Verbose, message.into(), optional_params);
    }

    fn fatal(&self, message: impl Into<String>, optional_params: &[&str]) {
        self.append(LogLevel::Fatal, message.into(), optional_params);
    }

    fn set_log_levels(&self, levels: Vec<LogLevel>) {
        self.state
            .lock()
            .expect("logger mutex poisoned")
            .options
            .log_levels = levels;
    }
}
