pub use nest_common::contracts::http_error::LogSink;
use std::sync::Arc;
#[derive(Clone)]
pub struct ExceptionHandler {
    logger: LogSink,
}
impl Default for ExceptionHandler {
    fn default() -> Self {
        Self::new(Arc::new(|s| eprintln!("[ExceptionHandler] {s}")))
    }
}
impl ExceptionHandler {
    pub fn new(logger: LogSink) -> Self {
        Self { logger }
    }
    pub fn handle(&self, exception: &dyn std::fmt::Display) {
        (self.logger)(&exception.to_string());
    }
}
