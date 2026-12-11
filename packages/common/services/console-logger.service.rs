use super::{
    LOG_LEVELS, LogEntry, LogLevel, LoggerService,
    logger_service::logger_methods,
    utils::{
        RedactOptions, createRedactor, formatLogTimestamp, getEnvLogLevels, isLogLevelEnabled,
        redact::Redactor,
    },
};
use serde_json::{Value, json};
use std::{
    sync::{Arc, Mutex},
    time::Instant,
};

pub type LogWriter = Arc<dyn Fn(LogLevel, &str) + Send + Sync>;

#[derive(Clone)]
pub struct ConsoleLoggerOptions {
    pub context: Option<String>,
    pub prefix: String,
    pub logLevels: Option<Vec<LogLevel>>,
    pub timestamp: bool,
    pub json: bool,
    pub colors: Option<bool>,
    pub compact: bool,
    pub redact: Option<RedactOptions>,
    pub writer: Option<LogWriter>,
}
impl Default for ConsoleLoggerOptions {
    fn default() -> Self {
        Self {
            context: None,
            prefix: "Nest".into(),
            logLevels: None,
            timestamp: false,
            json: false,
            colors: None,
            compact: true,
            redact: None,
            writer: None,
        }
    }
}
pub struct ConsoleLogger {
    options: ConsoleLoggerOptions,
    context: Option<String>,
    levels: Vec<LogLevel>,
    previous: Mutex<Option<Instant>>,
    redactor: Option<Redactor>,
}
impl Default for ConsoleLogger {
    fn default() -> Self {
        Self::new(ConsoleLoggerOptions::default())
    }
}
impl ConsoleLogger {
    pub fn new(options: ConsoleLoggerOptions) -> Self {
        let levels = options.logLevels.clone().unwrap_or_else(|| {
            getEnvLogLevels()
                .and_then(Result::ok)
                .unwrap_or_else(|| LOG_LEVELS.to_vec())
        });
        Self {
            context: options.context.clone(),
            redactor: options.redact.clone().map(createRedactor),
            options,
            levels,
            previous: Mutex::new(None),
        }
    }
    logger_methods!(log => Log, warn => Warn, error => Error, debug => Debug, verbose => Verbose, fatal => Fatal);

    pub fn getTimestamp(&self) -> String {
        formatLogTimestamp()
    }
    pub fn setLogLevels(&mut self, levels: Vec<LogLevel>) {
        self.levels = levels;
    }
    pub fn setContext(&mut self, context: impl Into<String>) {
        self.context = Some(context.into());
    }
    pub fn resetContext(&mut self) {
        self.context = self.options.context.clone();
    }
    pub fn isLevelEnabled(&self, level: LogLevel) -> bool {
        isLogLevelEnabled(level, &self.levels)
    }

    fn format(&self, mut entry: LogEntry) -> String {
        if let Some(redact) = &self.redactor {
            redact(&mut entry.message);
        }
        let context = entry.context.as_deref().or(self.context.as_deref());
        if self.options.json {
            let mut value = json!({
                "level": entry.level.as_str(),
                "pid": std::process::id(),
                "timestamp": chrono::Utc::now().timestamp_millis(),
                "message": entry.message,
            });
            if let Some(context) = context {
                value["context"] = Value::from(context);
            }
            if let Some(stack) = entry.stack {
                value["stack"] = Value::from(stack);
            }
            return if self.options.compact {
                value.to_string()
            } else {
                serde_json::to_string_pretty(&value).unwrap_or_else(|_| value.to_string())
            };
        }
        let message = match entry.message {
            Value::String(message) => message,
            value if self.options.compact => value.to_string(),
            value => serde_json::to_string_pretty(&value).unwrap_or_else(|_| value.to_string()),
        };
        let context = context
            .map(|context| format!("[{context}] "))
            .unwrap_or_default();
        let level = entry.level.as_str().to_ascii_uppercase();
        let line = format!(
            "[{}] {}  - {} {:>7} {context}{message}",
            self.options.prefix,
            std::process::id(),
            self.getTimestamp(),
            level
        );
        let mut line = if self
            .options
            .colors
            .unwrap_or_else(crate::utils::cli_colors::isColorAllowed)
        {
            let color = match entry.level {
                LogLevel::Verbose => 36,
                LogLevel::Debug => 35,
                LogLevel::Log => 32,
                LogLevel::Warn => 33,
                LogLevel::Error | LogLevel::Fatal => 31,
            };
            format!("\x1b[{color}m{line}\x1b[0m")
        } else {
            line
        };
        if self.options.timestamp {
            let now = Instant::now();
            if let Some(previous) = self.previous.lock().unwrap().replace(now) {
                line.push_str(&format!(
                    " +{}ms",
                    now.saturating_duration_since(previous).as_millis()
                ));
            }
        }
        if let Some(stack) = entry.stack {
            line.push_str(&format!("\n{stack}"));
        }
        line
    }
}
impl LoggerService for ConsoleLogger {
    fn write(&self, entry: LogEntry) {
        let level = entry.level;
        if !self.isLevelEnabled(level) {
            return;
        }
        let line = self.format(entry);
        if let Some(writer) = &self.options.writer {
            writer(level, &line);
        } else if level == LogLevel::Error {
            eprintln!("{line}");
        } else {
            println!("{line}");
        }
    }
    fn isLevelEnabled(&self, level: LogLevel) -> bool {
        ConsoleLogger::isLevelEnabled(self, level)
    }
}
