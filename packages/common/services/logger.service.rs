use super::{ConsoleLogger, ConsoleLoggerOptions, LogLevel, utils::isLogLevelEnabled};
use serde_json::Value;
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Clone, Debug)]
pub struct LogEntry {
    pub level: LogLevel,
    pub message: Value,
    pub context: Option<String>,
    pub stack: Option<String>,
}

pub trait LoggerService: Send + Sync {
    fn write(&self, entry: LogEntry);
    fn isLevelEnabled(&self, _level: LogLevel) -> bool {
        true
    }
}

macro_rules! logger_methods {
    ($($method:ident => $level:ident),* $(,)?) => {
        $(pub fn $method(&self, message: impl Into<serde_json::Value>) {
            LoggerService::write(self, LogEntry {
                level: LogLevel::$level, message: message.into(), context: None, stack: None,
            });
        })*
    };
}
pub(super) use logger_methods;

#[derive(Default)]
struct LoggerState {
    overrideLogger: Option<Arc<dyn LoggerService>>,
    disabled: bool,
    logLevels: Option<Vec<LogLevel>>,
    buffering: bool,
    buffer: Vec<(Arc<dyn LoggerService>, LogEntry)>,
}
fn state() -> &'static Mutex<LoggerState> {
    static LOGGER: OnceLock<Mutex<LoggerState>> = OnceLock::new();
    LOGGER.get_or_init(Mutex::default)
}
pub struct Logger {
    context: String,
    local: Arc<dyn LoggerService>,
}
impl Default for Logger {
    fn default() -> Self {
        Self::new("")
    }
}
impl Logger {
    pub fn new(context: impl Into<String>) -> Self {
        Self::withOptions(context, ConsoleLoggerOptions::default())
    }
    pub fn withOptions(context: impl Into<String>, options: ConsoleLoggerOptions) -> Self {
        Self {
            context: context.into(),
            local: Arc::new(ConsoleLogger::new(options)),
        }
    }
    logger_methods!(log => Log, warn => Warn, error => Error, debug => Debug, verbose => Verbose, fatal => Fatal);

    pub fn setLogLevels(levels: Vec<LogLevel>) {
        state().lock().unwrap().logLevels = Some(levels);
    }
    pub fn overrideLogger(service: Option<Arc<dyn LoggerService>>) {
        let old = {
            let mut state = state().lock().unwrap();
            state.disabled = service.is_none();
            std::mem::replace(&mut state.overrideLogger, service)
        };
        drop(old);
    }
    pub fn resetOverride() {
        let old = {
            let mut state = state().lock().unwrap();
            state.disabled = false;
            state.logLevels = None;
            state.overrideLogger.take()
        };
        drop(old);
    }
    pub fn attachBuffer() {
        state().lock().unwrap().buffering = true;
    }
    pub fn detachBuffer() {
        state().lock().unwrap().buffering = false;
    }
    pub fn flush() {
        let buffer = {
            let mut state = state().lock().unwrap();
            state.buffering = false;
            std::mem::take(&mut state.buffer)
        };
        for (logger, entry) in buffer {
            dispatch(logger, entry);
        }
    }
    pub fn asCoreLogSink(self: Arc<Self>) -> crate::contracts::http_error::LogSink {
        Arc::new(move |message| self.log(message))
    }
}
impl LoggerService for Logger {
    fn write(&self, mut entry: LogEntry) {
        if entry.context.is_none() && !self.context.is_empty() {
            entry.context = Some(self.context.clone());
        }
        {
            let mut state = state().lock().unwrap();
            if state.buffering {
                state.buffer.push((self.local.clone(), entry));
                return;
            }
        }
        dispatch(self.local.clone(), entry);
    }
    fn isLevelEnabled(&self, level: LogLevel) -> bool {
        target(self.local.clone(), level).is_some_and(|logger| logger.isLevelEnabled(level))
    }
}

fn target(local: Arc<dyn LoggerService>, level: LogLevel) -> Option<Arc<dyn LoggerService>> {
    let state = state().lock().unwrap();
    if state.disabled
        || state
            .logLevels
            .as_ref()
            .is_some_and(|levels| !isLogLevelEnabled(level, levels))
    {
        None
    } else {
        Some(state.overrideLogger.clone().unwrap_or(local))
    }
}
fn dispatch(local: Arc<dyn LoggerService>, entry: LogEntry) {
    if let Some(logger) = target(local, entry.level) {
        logger.write(entry);
    }
}
