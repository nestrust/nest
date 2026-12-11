use crate::contracts::http_error::LogSink;
use std::sync::Arc;
#[derive(Clone)]
pub struct LoggerOptions {
    pub sink: Option<LogSink>,
    pub bufferLogs: bool,
    pub autoFlushLogs: bool,
}
impl Default for LoggerOptions {
    fn default() -> Self {
        Self {
            sink: Some(Arc::new(|message| eprintln!("{message}"))),
            bufferLogs: false,
            autoFlushLogs: true,
        }
    }
}
#[derive(Clone, Default)]
pub struct NestApplicationContextOptions {
    pub logger: LoggerOptions,
    pub abortOnError: bool,
    pub snapshot: bool,
}
